//! Seed data that has to exist in every environment.
//!
//! Upserts are used so that running this repeatedly never creates duplicates.

use mongodb::{
    Database,
    bson::{Document, doc},
};

use super::{
    schema::{STOPS, TEAMS},
    stops::{self, Stop},
};

pub const TEAM_NAME: &str = "V.I.B.E.";
const TEAM_MEMBERS: [&str; 3] = ["Karel Lukeš", "Kryštof Jurda", "Jindřich Kraina"];

pub async fn apply(db: &Database) -> mongodb::error::Result<()> {
    db.collection::<Document>(TEAMS)
        .update_one(
            doc! { "name": TEAM_NAME },
            doc! { "$set": { "members": TEAM_MEMBERS.to_vec() } },
        )
        .upsert(true)
        .await?;

    let stops = stops::seed_data()
        .map_err(|error| mongodb::error::Error::custom(format!("invalid stops.csv: {error}")))?;
    let collection = db.collection::<Stop>(STOPS);
    for stop in &stops {
        collection
            .replace_one(doc! { "_id": stop.id }, stop)
            .upsert(true)
            .await?;
    }
    let max_id = stops.iter().map(|stop| stop.id).max().unwrap_or(0);
    stops::reserve_ids_up_to(db, max_id).await?;
    tracing::info!(count = stops.len(), "seeded stops");

    Ok(())
}
