//! Seed data that has to exist in every environment.
//!
//! Upserts are used so that running this repeatedly never creates duplicates.

use mongodb::{
    Database,
    bson::{Document, doc},
};

use super::schema::TEAMS;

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

    Ok(())
}
