use mongodb::bson::Uuid;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, Serialize, ToSchema, Debug)]
pub struct Stop {
    #[serde(rename = "_id")]
    #[schema(value_type = String, format = Uuid)]
    pub id: Uuid,
    pub name: String,
    pub image_url: String,
    pub is_transfer: bool,
    pub x: f64,
    pub y: f64,
    pub wheelchair_accessible: bool,
    pub has_shelter: bool,
    pub has_bench: bool,
    pub has_ticket_machine: bool,
    pub has_display: bool,
}
