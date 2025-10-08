use chrono::NaiveDateTime;
use deadpool_diesel::postgres::Pool;
use diesel::{
    ExpressionMethods, Insertable, QueryDsl, RunQueryDsl, Selectable, SelectableHelper,
    prelude::Queryable,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{database::schema::history, error::Error};

// Define a struct representing the database schema for history
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Queryable, Selectable, utoipa::ToSchema)]
#[diesel(table_name = history)] // Use the 'history' table
#[diesel(check_for_backend(diesel::pg::Pg))] // Check compatibility with PostgreSQL
pub struct History {
    pub id: i64,
    pub datetime: NaiveDateTime,
    pub filters: Value,
}

// Define a struct for inserting new records into the database
#[derive(Deserialize, Insertable)]
#[diesel(table_name = history)] // Use the 'history' table
pub struct NewHistory {
    pub datetime: NaiveDateTime,
    pub filters: Value,
}

pub async fn push(pool: &Pool, datetime: NaiveDateTime, filters: Value) -> Result<(), Error> {
    // Get a database connection from the pool
    let conn = pool.get().await?;

    conn.interact(move |conn| {
        diesel::insert_into(history::table)
            .values(NewHistory { datetime, filters })
            .execute(conn)?;
        Ok(())
    })
    .await?
}

pub async fn get_latest<const N: i64>(pool: &Pool) -> Result<Vec<History>, Error> {
    // Get a database connection from the pool
    let conn = pool.get().await?;

    conn.interact(move |conn| {
        let rows = history::table
            .order(history::id.desc())
            .limit(N)
            .select(History::as_select())
            .load(conn)?;

        Ok(rows)
    })
    .await?
}
