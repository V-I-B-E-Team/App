use serde::{Deserialize, Deserializer, Serialize};
use utoipa::ToSchema;

/// Seed data for the `stops` collection, compiled into the binary.
///
/// `image_url` points at a file in `frontend/public` (served by Next.js).
const STOPS_CSV: &str = include_str!("stops.csv");

#[derive(Deserialize, Serialize, ToSchema, Debug)]
pub struct Stop {
    #[serde(rename = "_id", alias = "id")]
    pub id: i64,
    pub name: String,
    /// Lines that serve this stop. In the CSV: separated by `;`.
    #[serde(deserialize_with = "semicolon_list")]
    pub lines: Vec<String>,
    pub is_transfer: bool,
    /// Lines you can transfer between here. In the CSV: separated by `;`.
    #[serde(deserialize_with = "semicolon_list")]
    pub transfer_lines: Vec<String>,
    pub x: f64,
    pub y: f64,
    pub wheelchair_accessible: bool,
    pub has_shelter: bool,
    pub has_bench: bool,
    pub has_ticket_machine: bool,
    pub has_display: bool,
    pub image_url: String,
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
        assert!(stops.iter().all(|stop| !stop.image_url.is_empty()));
        assert!(stops[0].transfer_lines.is_empty());
    }

    #[test]
    fn seed_images_exist() {
        let public = concat!(env!("CARGO_MANIFEST_DIR"), "/../frontend/public");
        for stop in seed_data().unwrap() {
            let path = format!("{public}{}", stop.image_url);
            assert!(
                std::path::Path::new(&path).is_file(),
                "missing image for {}: {path}",
                stop.name
            );
        }
    }
}
