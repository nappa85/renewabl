use chrono::{Datelike, NaiveDateTime, NaiveTime, Timelike};
use deadpool_diesel::postgres::Pool;
use diesel::{
    ExpressionMethods, QueryDsl, RunQueryDsl, Selectable, SelectableHelper,
    connection::DefaultLoadingMode, prelude::Queryable,
};
use serde::{Deserialize, Serialize};

use crate::{database::schema::timeseries, error::Error};

// define_sql_function! {
//     fn date_trunc(interval: Interval, datetime: Timestamp) -> Timestamp;
// }
// define_sql_function! {
//     fn sum(value: BigInt) -> BigInt;
// }

// Define a struct representing the database schema for timeseries
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Queryable, Selectable, utoipa::ToSchema)]
#[diesel(table_name = timeseries)] // Use the 'timeseries' table
#[diesel(check_for_backend(diesel::pg::Pg))] // Check compatibility with PostgreSQL
pub struct TimeSerie {
    pub datetime: NaiveDateTime,
    pub value: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Granularity {
    Hourly,
    Daily,
    Monthly,
}

impl Granularity {
    //     fn as_expression(&self) -> impl Expression {
    //         match self {
    //             Self::Hourly => date_trunc(
    //                 PgInterval::from_microseconds(3_600_000_000),
    //                 timeseries::datetime,
    //             ),
    //             Self::Daily => date_trunc(PgInterval::from_days(1), timeseries::datetime),
    //             Self::Monthly => date_trunc(PgInterval::from_months(1), timeseries::datetime),
    //         }
    //     }
    fn nearest(&self, datetime: NaiveDateTime) -> NaiveDateTime {
        match self {
            Self::Hourly => {
                let time = datetime.time();
                let Some(time) = time.with_minute(0) else {
                    unreachable!();
                };
                let Some(time) = time.with_second(0) else {
                    unreachable!();
                };
                let Some(time) = time.with_nanosecond(0) else {
                    unreachable!();
                };
                datetime.date().and_time(time)
            }
            Self::Daily => datetime.date().and_time(NaiveTime::default()),
            Self::Monthly => {
                let date = datetime.date();
                let Some(date) = date.with_day0(0) else {
                    unreachable!();
                };
                date.and_time(NaiveTime::default())
            }
        }
    }
}

pub async fn aggregate(
    pool: &Pool,
    from_date: Option<NaiveDateTime>,
    to_date: Option<NaiveDateTime>,
    granularity: Granularity,
) -> Result<Vec<TimeSerie>, Error> {
    // Get a database connection from the pool
    let conn = pool.get().await?;

    conn.interact(move |conn| {
        let mut query = timeseries::table.into_boxed();

        if let Some(datetime) = from_date {
            query = query.filter(timeseries::datetime.ge(datetime));
        }
        if let Some(datetime) = to_date {
            query = query.filter(timeseries::datetime.le(datetime));
        }

        // trying to group by granularity this way we are hit by a recursion limit problem on the type system
        // // Group by granularity
        // query
        //     .group_by(granularity.as_expression())
        //     .select((granularity.as_expression(), sum(timeseries::value)))
        //     .load::<TimeSerie>(conn)
        calc_aggregation(
            granularity,
            query
                .select(TimeSerie::as_select())
                .load_iter::<TimeSerie, DefaultLoadingMode>(conn)?,
        )
    })
    .await?
}

// testable function
fn calc_aggregation(
    granularity: Granularity,
    iter: impl IntoIterator<Item = Result<TimeSerie, diesel::result::Error>>,
) -> Result<Vec<TimeSerie>, Error> {
    iter.into_iter()
        .try_fold(vec![], |mut acc: Vec<TimeSerie>, item| {
            let TimeSerie { datetime, value } = item?;
            let nearest = granularity.nearest(datetime);
            match acc.last_mut() {
                Some(last) if last.datetime == nearest => {
                    last.value += value;
                }
                _ => {
                    acc.push(TimeSerie {
                        datetime: nearest,
                        value,
                    });
                }
            }
            Ok(acc)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn granularity() {
        let date = NaiveDateTime::parse_from_str("2001-01-10T01:10:01Z", "%+").unwrap();
        assert_eq!(
            Granularity::Hourly.nearest(date),
            NaiveDateTime::parse_from_str("2001-01-10T01:00:00Z", "%+").unwrap()
        );
        assert_eq!(
            Granularity::Daily.nearest(date),
            NaiveDateTime::parse_from_str("2001-01-10T00:00:00Z", "%+").unwrap()
        );
        assert_eq!(
            Granularity::Monthly.nearest(date),
            NaiveDateTime::parse_from_str("2001-01-01T00:00:00Z", "%+").unwrap()
        );
    }

    #[test]
    fn aggregation() {
        let values = [
            TimeSerie {
                datetime: NaiveDateTime::parse_from_str("2001-01-10T01:00:00Z", "%+").unwrap(),
                value: 1,
            },
            TimeSerie {
                datetime: NaiveDateTime::parse_from_str("2001-01-10T02:00:00Z", "%+").unwrap(),
                value: 1,
            },
            TimeSerie {
                datetime: NaiveDateTime::parse_from_str("2001-01-20T03:00:00Z", "%+").unwrap(),
                value: 1,
            },
            TimeSerie {
                datetime: NaiveDateTime::parse_from_str("2001-01-20T04:00:00Z", "%+").unwrap(),
                value: 1,
            },
            TimeSerie {
                datetime: NaiveDateTime::parse_from_str("2001-01-30T05:00:00Z", "%+").unwrap(),
                value: 1,
            },
            TimeSerie {
                datetime: NaiveDateTime::parse_from_str("2001-01-30T06:00:00Z", "%+").unwrap(),
                value: 1,
            },
        ];

        assert_eq!(
            calc_aggregation(Granularity::Hourly, values.clone().map(Ok)).unwrap(),
            vec![
                TimeSerie {
                    datetime: NaiveDateTime::parse_from_str("2001-01-10T01:00:00Z", "%+").unwrap(),
                    value: 1
                },
                TimeSerie {
                    datetime: NaiveDateTime::parse_from_str("2001-01-10T02:00:00Z", "%+").unwrap(),
                    value: 1
                },
                TimeSerie {
                    datetime: NaiveDateTime::parse_from_str("2001-01-20T03:00:00Z", "%+").unwrap(),
                    value: 1
                },
                TimeSerie {
                    datetime: NaiveDateTime::parse_from_str("2001-01-20T04:00:00Z", "%+").unwrap(),
                    value: 1
                },
                TimeSerie {
                    datetime: NaiveDateTime::parse_from_str("2001-01-30T05:00:00Z", "%+").unwrap(),
                    value: 1
                },
                TimeSerie {
                    datetime: NaiveDateTime::parse_from_str("2001-01-30T06:00:00Z", "%+").unwrap(),
                    value: 1
                },
            ]
        );

        assert_eq!(
            calc_aggregation(Granularity::Daily, values.clone().map(Ok)).unwrap(),
            vec![
                TimeSerie {
                    datetime: NaiveDateTime::parse_from_str("2001-01-10T00:00:00Z", "%+").unwrap(),
                    value: 2
                },
                TimeSerie {
                    datetime: NaiveDateTime::parse_from_str("2001-01-20T00:00:00Z", "%+").unwrap(),
                    value: 2
                },
                TimeSerie {
                    datetime: NaiveDateTime::parse_from_str("2001-01-30T00:00:00Z", "%+").unwrap(),
                    value: 2
                },
            ]
        );

        assert_eq!(
            calc_aggregation(Granularity::Monthly, values.map(Ok)).unwrap(),
            vec![TimeSerie {
                datetime: NaiveDateTime::parse_from_str("2001-01-01T00:00:00Z", "%+").unwrap(),
                value: 6
            },]
        );
    }
}
