//! Declarative database schema.
//!
//! MongoDB doesn't need classic migrations, so the schema is described here and
//! synchronised on every start: missing collections are created, validators are
//! (re)applied and indexes are ensured.
//!
//! **To change the schema**, edit [`collections`] (add a collection, change a
//! validator, add an index). The change is applied automatically on the next
//! start. If existing documents would stop matching a new validator, also update
//! them in a step in this module, before the validator is applied.

use mongodb::{
    Database, IndexModel,
    bson::{Document, doc},
    options::IndexOptions,
};

/// The definition of one collection.
pub struct CollectionSpec {
    pub name: &'static str,
    /// `$jsonSchema` validator enforced by MongoDB.
    pub validator: Document,
    pub indexes: Vec<IndexModel>,
}

pub const TEAMS: &str = "teams";
pub const STOPS: &str = "stops";
/// Auto-increment counters (`{ _id: <name>, seq: <last used value> }`).
pub const COUNTERS: &str = "counters";

/// All collections the application uses.
pub fn collections() -> Vec<CollectionSpec> {
    vec![
        CollectionSpec {
            name: TEAMS,
            validator: doc! {
                "$jsonSchema": {
                    "bsonType": "object",
                    "required": ["name", "members"],
                    "properties": {
                        "name": { "bsonType": "string", "minLength": 1 },
                        "members": {
                            "bsonType": "array",
                            "items": { "bsonType": "string" },
                        },
                    },
                },
            },
            indexes: vec![
                IndexModel::builder()
                    .keys(doc! { "name": 1 })
                    .options(
                        IndexOptions::builder()
                            .name("teams_name_unique".to_owned())
                            .unique(true)
                            .build(),
                    )
                    .build(),
            ],
        },
        CollectionSpec {
            name: STOPS,
            validator: doc! {
                "$jsonSchema": {
                    "bsonType": "object",
                    "required": [
                        "_id", "name", "image_url",
                        "wheelchair_accessible", "has_shelter", "has_ticket_machine",
                    ],
                    "additionalProperties": false,
                    "properties": {
                        "_id": { "bsonType": "long" }, // PK
                        "name": { "bsonType": "string", "minLength": 1, "maxLength": 255 },
                        "image_url": { "bsonType": ["string", "null"], "maxLength": 255 },
                        "lines": { "bsonType": "array", "items": { "bsonType": "string" } },
                        "is_transfer": { "bsonType": "bool" },
                        "transfer_lines": { "bsonType": "array", "items": { "bsonType": "string" } },
                        "x": { "bsonType": "double" },
                        "y": { "bsonType": "double" },
                        "wheelchair_accessible": { "bsonType": "bool" },
                        "has_shelter": { "bsonType": "bool" },
                        "has_bench": { "bsonType": "bool" },
                        "has_ticket_machine": { "bsonType": "bool" },
                        "has_display": { "bsonType": "bool" },
                    },
                },
            },
            indexes: vec![
                IndexModel::builder()
                    .keys(doc! { "name" : 1})
                    .options(
                        IndexOptions::builder()
                            .name("stops_name_unique".to_owned())
                            .unique(true)
                            .build(),
                    )
                    .build(),
            ],
        },
        CollectionSpec {
            name: COUNTERS,
            validator: doc! {
                "$jsonSchema": {
                    "bsonType": "object",
                    "required": ["_id", "seq"],
                    "additionalProperties": false,
                    "properties": {
                        "_id": { "bsonType": "string" },
                        "seq": { "bsonType": "long" },
                    },
                },
            },
            indexes: vec![],
        },
    ]
}

/// Creates or updates all collections, validators and indexes.
pub async fn apply(db: &Database) -> mongodb::error::Result<()> {
    let existing = db.list_collection_names().await?;

    for spec in collections() {
        if existing.iter().any(|name| name == spec.name) {
            // Keep the validator in sync with the code for existing collections.
            db.run_command(doc! {
                "collMod": spec.name,
                "validator": spec.validator.clone(),
                "validationLevel": "strict",
                "validationAction": "error",
            })
            .await?;
        } else {
            db.create_collection(spec.name)
                .validator(spec.validator.clone())
                .await?;
            tracing::info!(collection = spec.name, "created collection");
        }

        if !spec.indexes.is_empty() {
            // `createIndexes` is a no-op for indexes that already exist.
            db.collection::<Document>(spec.name)
                .create_indexes(spec.indexes)
                .await?;
        }
    }

    Ok(())
}
