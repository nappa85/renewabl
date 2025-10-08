use axum::Router;
use utoipa::openapi::{Info, Server};
use utoipa_axum::{router::OpenApiRouter, routes};
use utoipa_swagger_ui::SwaggerUi;

use crate::state::State;

mod time_serie;

// Function to create the main application router
pub fn init(state: State) -> Router {
    let (router, mut open_api) = OpenApiRouter::new()
        // Define the routes
        .routes(routes!(time_serie::get))
        .routes(routes!(time_serie::history::get))
        // Attach the application state to the router
        .with_state(state)
        .split_for_parts();

    open_api.info = Info::new("Renewabl API", env!("CARGO_PKG_VERSION"));
    open_api.servers = Some(vec![Server::new('/')]);

    router.merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openAPI.json", open_api))
}
