//! `/api/v1/stops`: stop management (CRUD).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use futures_util::TryStreamExt;
use mongodb::{
    Collection,
    bson::{Bson, doc},
    error::{Error, ErrorKind, WriteFailure},
    options::ReturnDocument,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{AppState, db};

const MAX_LENGTH: usize = 255;

/// A stop as returned by the API.
#[derive(Serialize, ToSchema, Debug)]
pub struct Stop {
    #[schema(read_only, example = 12)]
    pub id: i64,
    #[schema(example = "Cejl")]
    pub name: String,
    #[schema(required = true, example = "https://example.com/stops/cejl.jpg")]
    pub image_url: Option<String>,
    #[schema(example = true)]
    pub wheelchair_accessible: bool,
    #[schema(example = true)]
    pub has_shelter: bool,
    #[schema(example = false)]
    pub has_ticket_machine: bool,
}

impl From<db::stops::Stop> for Stop {
    fn from(stop: db::stops::Stop) -> Self {
        Self {
            id: stop.id,
            name: stop.name,
            image_url: stop.image_url,
            wheelchair_accessible: stop.wheelchair_accessible,
            has_shelter: stop.has_shelter,
            has_ticket_machine: stop.has_ticket_machine,
        }
    }
}

/// The writable fields of a stop (body of create and update).
#[derive(Deserialize, ToSchema, Debug)]
pub struct StopInput {
    #[schema(example = "Cejl")]
    pub name: String,
    #[serde(default)]
    #[schema(example = "https://example.com/stops/cejl.jpg")]
    pub image_url: Option<String>,
    #[schema(example = true)]
    pub wheelchair_accessible: bool,
    #[schema(example = true)]
    pub has_shelter: bool,
    #[schema(example = false)]
    pub has_ticket_machine: bool,
}

impl StopInput {
    /// Trims the strings and checks the limits the database enforces.
    fn validated(mut self) -> Result<Self, ApiError> {
        self.name = self.name.trim().to_owned();
        if self.name.is_empty() {
            return Err(unprocessable("`name` must not be empty"));
        }
        if self.name.chars().count() > MAX_LENGTH {
            return Err(unprocessable("`name` is longer than 255 characters"));
        }

        self.image_url = self
            .image_url
            .map(|url| url.trim().to_owned())
            .filter(|url| !url.is_empty());
        if self
            .image_url
            .as_ref()
            .is_some_and(|url| url.chars().count() > MAX_LENGTH)
        {
            return Err(unprocessable("`image_url` is longer than 255 characters"));
        }

        Ok(self)
    }
}

type ApiError = (StatusCode, String);

fn stops(state: &AppState) -> Collection<db::stops::Stop> {
    state.db.collection(db::schema::STOPS)
}

#[utoipa::path(
    get,
    path = "/api/v1/stops",
    tag = "Stops",
    operation_id = "getStops",
    summary = "List all stops",
    responses((status = 200, description = "List of stops", body = Vec<Stop>))
)]
pub async fn get_stops(State(state): State<AppState>) -> Result<Json<Vec<Stop>>, ApiError> {
    let stops: Vec<db::stops::Stop> = stops(&state)
        .find(doc! {})
        .sort(doc! { "_id": 1 })
        .await
        .map_err(database_error)?
        .try_collect()
        .await
        .map_err(database_error)?;

    Ok(Json(stops.into_iter().map(Stop::from).collect()))
}

#[utoipa::path(
    post,
    path = "/api/v1/stops",
    tag = "Stops",
    operation_id = "createStop",
    summary = "Create a new stop",
    request_body = StopInput,
    responses(
        (status = 201, description = "Stop created successfully", body = Stop),
        (status = 409, description = "A stop with this name already exists"),
        (status = 422, description = "Invalid input"),
    )
)]
pub async fn create_stop(
    State(state): State<AppState>,
    Json(input): Json<StopInput>,
) -> Result<(StatusCode, Json<Stop>), ApiError> {
    let input = input.validated()?;
    let id = db::stops::next_id(&state.db)
        .await
        .map_err(database_error)?;

    let stop = db::stops::Stop {
        id,
        name: input.name,
        image_url: input.image_url,
        wheelchair_accessible: input.wheelchair_accessible,
        has_shelter: input.has_shelter,
        has_ticket_machine: input.has_ticket_machine,
        lines: Vec::new(),
        is_transfer: None,
        transfer_lines: Vec::new(),
        x: None,
        y: None,
        has_bench: None,
        has_display: None,
    };
    stops(&state).insert_one(&stop).await.map_err(write_error)?;

    Ok((StatusCode::CREATED, Json(stop.into())))
}

#[utoipa::path(
    get,
    path = "/api/v1/stops/{id}",
    tag = "Stops",
    operation_id = "getStop",
    summary = "Get stop detail",
    params(("id" = i64, Path, description = "Stop ID", example = 12)),
    responses(
        (status = 200, description = "Stop detail", body = Stop),
        (status = 404, description = "Stop not found"),
    )
)]
pub async fn get_stop(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Stop>, ApiError> {
    stops(&state)
        .find_one(doc! { "_id": id })
        .await
        .map_err(database_error)?
        .map(|stop| Json(stop.into()))
        .ok_or_else(|| not_found(id))
}

#[utoipa::path(
    put,
    path = "/api/v1/stops/{id}",
    tag = "Stops",
    operation_id = "updateStop",
    summary = "Update a stop",
    params(("id" = i64, Path, description = "Stop ID", example = 12)),
    request_body = StopInput,
    responses(
        (status = 200, description = "Stop updated successfully", body = Stop),
        (status = 404, description = "Stop not found"),
        (status = 409, description = "A stop with this name already exists"),
        (status = 422, description = "Invalid input"),
    )
)]
pub async fn update_stop(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<StopInput>,
) -> Result<Json<Stop>, ApiError> {
    let input = input.validated()?;

    // Only the API fields are replaced; extra seed data (lines, position, …) stays.
    stops(&state)
        .find_one_and_update(
            doc! { "_id": id },
            doc! { "$set": {
                "name": input.name,
                "image_url": input.image_url.map_or(Bson::Null, Bson::String),
                "wheelchair_accessible": input.wheelchair_accessible,
                "has_shelter": input.has_shelter,
                "has_ticket_machine": input.has_ticket_machine,
            } },
        )
        .return_document(ReturnDocument::After)
        .await
        .map_err(write_error)?
        .map(|stop| Json(stop.into()))
        .ok_or_else(|| not_found(id))
}

#[utoipa::path(
    delete,
    path = "/api/v1/stops/{id}",
    tag = "Stops",
    operation_id = "deleteStop",
    summary = "Delete a stop",
    params(("id" = i64, Path, description = "Stop ID", example = 12)),
    responses(
        (status = 204, description = "Stop deleted successfully"),
        (status = 404, description = "Stop not found"),
    )
)]
pub async fn delete_stop(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let result = stops(&state)
        .delete_one(doc! { "_id": id })
        .await
        .map_err(database_error)?;

    if result.deleted_count == 0 {
        Err(not_found(id))
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}

fn not_found(id: i64) -> ApiError {
    (StatusCode::NOT_FOUND, format!("Stop {id} not found"))
}

fn unprocessable(message: &str) -> ApiError {
    (StatusCode::UNPROCESSABLE_ENTITY, message.to_owned())
}

/// Like [`database_error`], but reports a duplicate stop name as 409.
fn write_error(error: Error) -> ApiError {
    if is_duplicate_key(&error) {
        (
            StatusCode::CONFLICT,
            "A stop with this name already exists".to_owned(),
        )
    } else {
        database_error(error)
    }
}

fn is_duplicate_key(error: &Error) -> bool {
    const DUPLICATE_KEY: i32 = 11000;
    match error.kind.as_ref() {
        ErrorKind::Write(WriteFailure::WriteError(error)) => error.code == DUPLICATE_KEY,
        ErrorKind::Command(error) => error.code == DUPLICATE_KEY,
        _ => false,
    }
}

fn database_error(error: Error) -> ApiError {
    tracing::error!(%error, "stops: database error");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "Database error".to_owned(),
    )
}
