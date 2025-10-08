use axum::{http::StatusCode, response::IntoResponse};

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub enum Error {
    Pool(#[from] deadpool_diesel::PoolError),
    Interact(#[from] deadpool_diesel::InteractError),
    Diesel(#[from] diesel::result::Error),
    Json(#[from] serde_json::Error),
}

// Implement the `IntoResponse` trait for the `AppError` enumeration
impl IntoResponse for Error {
    // Define the conversion to an Axum response
    fn into_response(self) -> axum::response::Response {
        (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()).into_response()
    }
}
