use deadpool_diesel::postgres::Pool;
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

// Embed database migrations
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations/");

// Asynchronous function to run database migrations
pub async fn run(pool: &Pool) -> Result<(), Error> {
    // Get a database connection from the pool
    let conn = pool.get().await?;
    // Run pending migrations on the connection
    conn.interact(|conn| {
        conn.run_pending_migrations(MIGRATIONS)?;
        Ok(())
    })
    .await?
}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub enum Error {
    Pool(#[from] deadpool_diesel::PoolError),
    Interact(#[from] deadpool_diesel::InteractError),
    Migration(#[from] Box<dyn std::error::Error + Send + Sync + 'static>),
}
