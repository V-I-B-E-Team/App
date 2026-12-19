//! Database connection and automatic preparation.
//!
//! Tour de Cloud has no persistent storage, so every deployment starts with an
//! empty MongoDB. On every start the backend therefore:
//!
//! 1. waits until MongoDB accepts connections ([`connect`]),
//! 2. applies the declarative schema from [`schema`] (collections, JSON-schema
//!    validators and indexes),
//! 3. inserts the seed data from [`seed`].
//!
//! Every step is idempotent, so it is safe to run against a fresh database as
//! well as against one that already contains data.

pub mod schema;
pub mod seed;
pub mod stops;

use std::time::Duration;

use mongodb::{Client, Database, bson::doc};

/// Name of the application database.
pub const DATABASE_NAME: &str = "tour_de_app";

/// Connects to MongoDB and retries until the server answers a ping.
///
/// There is no start-up ordering on Tour de Cloud, so the database container
/// may come up after the backend. We keep retrying instead of crashing.
pub async fn connect(uri: &str) -> mongodb::error::Result<Client> {
    let client = Client::with_uri_str(uri).await?;

    let mut attempt: u32 = 1;
    loop {
        match client
            .database("admin")
            .run_command(doc! { "ping": 1 })
            .await
        {
            Ok(_) => {
                tracing::info!(attempt, "connected to MongoDB");
                return Ok(client);
            }
            Err(error) => {
                let delay = Duration::from_secs(u64::from(attempt.min(5)));
                tracing::warn!(attempt, %error, "MongoDB is not ready yet, retrying in {delay:?}");
                tokio::time::sleep(delay).await;
                attempt += 1;
            }
        }
    }
}

/// Brings the database structure and seed data up to date.
pub async fn prepare(db: &Database) -> mongodb::error::Result<()> {
    schema::apply(db).await?;
    seed::apply(db).await?;
    tracing::info!(database = db.name(), "database is prepared");
    Ok(())
}
