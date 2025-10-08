use anyhow::Context;
use deadpool_diesel::{
    Runtime,
    postgres::{Manager, Pool},
};
use renewabl::{config::Config, migration, router, state::State};

// Main asynchronous function to start the application
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing for logging
    tracing_subscriber::fmt::init();

    // Load application configuration
    let Config {
        database_url,
        bind_addr,
    } = Config::load().context("Failed to load config")?;

    // Create a connection manager for the database pool
    let manager = Manager::new(database_url, Runtime::Tokio1);
    // Build the connection pool
    let pool = Pool::builder(manager)
        .build()
        .context("Failed to create connection pool")?;

    // Run database migrations
    if let Err(err) = migration::run(&pool).await {
        anyhow::bail!("Failed to run migrations: {err}");
    }

    // Create application state containing the connection pool
    let state = State::new(pool);

    // Create the application router with the defined routes
    let app = router::init(state);

    // Log the server address
    tracing::info!("listening on http://{}", bind_addr);

    // Bind the server to the specified address
    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .context("Failed to bind")?;

    // Start the axum server
    axum::serve(listener, app)
        .await
        .context("Server failed to run")?;

    Ok(())
}
