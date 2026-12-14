use mongodb::{Database, bson::doc, options::ReturnDocument};
use serde::{Deserialize, Deserializer, Serialize};

use super::schema::COUNTERS;

/// Seed data for the `stops` collection, compiled into the binary.
///
/// `image_url` points at a file in `frontend/public` (served by Next.js).
const STOPS_CSV: &str = include_str!("stops.csv");

/// A stop as stored in MongoDB.
///
/// Only the fields the API exposes are mandatory. The rest come from the seed
/// CSV and are missing on stops created through the API.
#[derive(Deserialize, Serialize, Debug)]
pub struct Stop {
    #[serde(rename = "_id", alias = "id")]
    pub id: i64,
    pub name: String,
    pub image_url: Option<String>,
    pub wheelchair_accessible: bool,
    pub has_shelter: bool,
    pub has_ticket_machine: bool,

    /// Lines that serve this stop. In the CSV: separated by `;`.
    #[serde(
        default,
        deserialize_with = "semicolon_list",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub lines: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_transfer: Option<bool>,
    /// Lines you can transfer between here. In the CSV: separated by `;`.
    #[serde(
        default,
        deserialize_with = "semicolon_list",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub transfer_lines: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_bench: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_display: Option<bool>,
}

/// Accepts both a `"A;B"` string (CSV) and an array (BSON / JSON).
fn semicolon_list<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Raw {
        List(Vec<String>),
        Text(String),
    }

    Ok(match Raw::deserialize(deserializer)? {
        Raw::List(list) => list,
        Raw::Text(text) => text
            .split(';')
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect(),
    })
}

/// Parses the bundled `stops.csv`.
pub fn seed_data() -> Result<Vec<Stop>, csv::Error> {
    csv::Reader::from_reader(STOPS_CSV.as_bytes())
        .deserialize()
        .collect()
}

/// Counter document in [`COUNTERS`] that hands out stop IDs.
const ID_COUNTER: &str = "stops";

/// Returns a new, unused stop ID (MongoDB has no auto-increment).
pub async fn next_id(db: &Database) -> mongodb::error::Result<i64> {
    let counter = db
        .collection::<mongodb::bson::Document>(COUNTERS)
        .find_one_and_update(
            doc! { "_id": ID_COUNTER },
            doc! { "$inc": { "seq": 1_i64 } },
        )
        .upsert(true)
        .return_document(ReturnDocument::After)
        .await?
        .ok_or_else(|| mongodb::error::Error::custom("upsert returned no counter"))?;

    counter
        .get_i64("seq")
        .map_err(|error| mongodb::error::Error::custom(format!("invalid stop counter: {error}")))
}

/// Makes sure [`next_id`] never returns an ID up to `max_id` (e.g. seeded stops).
pub async fn reserve_ids_up_to(db: &Database, max_id: i64) -> mongodb::error::Result<()> {
    db.collection::<mongodb::bson::Document>(COUNTERS)
        .update_one(
            doc! { "_id": ID_COUNTER },
            doc! { "$max": { "seq": max_id } },
        )
        .upsert(true)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_csv_parses() {
        let stops = seed_data().expect("stops.csv is valid");
        assert_eq!(stops.len(), 15);

        let ada = stops.iter().find(|stop| stop.id == 2).unwrap();
        assert_eq!(ada.lines, ["A", "B"]);
        assert_eq!(ada.transfer_lines, ["A", "B"]);
        assert!(stops.iter().all(|stop| stop.image_url.is_some()));
        assert!(stops[0].transfer_lines.is_empty());
    }

    #[test]
    fn seed_images_exist() {
        let public = concat!(env!("CARGO_MANIFEST_DIR"), "/../frontend/public");
        for stop in seed_data().unwrap() {
            let image_url = stop.image_url.expect("seeded stops have an image");
            let path = format!("{public}{image_url}");
            assert!(
                std::path::Path::new(&path).is_file(),
                "missing image for {}: {path}",
                stop.name
            );
        }
    }
}
