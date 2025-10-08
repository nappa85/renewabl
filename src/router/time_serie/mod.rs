use axum::{
    Json,
    extract::{Query, State as AxumState},
};
use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    database::{
        history as database_history,
        time_serie::{self, Granularity, TimeSerie},
    },
    error::Error,
    state::State,
};

pub mod history;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSerieRequest {
    from_date: Option<NaiveDateTime>,
    to_date: Option<NaiveDateTime>,
    granularity: Granularity,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct TimeSerieResponse {
    time_series: Vec<TimeSerie>,
}

#[utoipa::path(
    get,
    path = "/time_series",
    responses((status = OK, body = TimeSerieResponse))
)]
pub async fn get(
    AxumState(state): AxumState<State>,
    Query(filters): Query<TimeSerieRequest>,
) -> Result<Json<TimeSerieResponse>, Error> {
    database_history::push(
        &state.pool,
        Utc::now().naive_utc(),
        serde_json::to_value(filters.clone())?,
    )
    .await?;

    let TimeSerieRequest {
        from_date,
        to_date,
        granularity,
    } = filters;
    time_serie::aggregate(&state.pool, from_date, to_date, granularity)
        .await
        .map(|time_series| Json(TimeSerieResponse { time_series }))
}
