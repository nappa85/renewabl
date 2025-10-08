use axum::{Json, extract::State as AxumState};
use serde::Serialize;

use crate::{
    database::history::{self, History},
    error::Error,
    state::State,
};

#[derive(Serialize, utoipa::ToSchema)]
pub struct HistoryResponse {
    history: Vec<History>,
}

#[utoipa::path(
    get,
    path = "/time_series/history",
    responses((status = OK, body = HistoryResponse))
)]
pub async fn get(AxumState(state): AxumState<State>) -> Result<Json<HistoryResponse>, Error> {
    history::get_latest::<10>(&state.pool)
        .await
        .map(|history| Json(HistoryResponse { history }))
}
