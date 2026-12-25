//! `/api/v1/stops`: stop management (CRUD).
//!
//! Follows the assignment's OpenAPI spec: every error is a JSON
//! `{ "error": "..." }` body, invalid input or IDs are 400, unknown IDs 404.
//! Operations that modify data require the administrator API key ([`Admin`]).

use axum::{
    Json,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use futures_util::TryStreamExt;
use mongodb::{
    Collection,
    bson::{Bson, doc},
    error::{ErrorKind, WriteFailure},
    options::ReturnDocument,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::auth::Admin;
use crate::{AppState, db};

const MAX_LENGTH: usize = 255;

/// A stop as returned by the API.
#[derive(Serialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct Stop {
    #[schema(read_only, example = 12)]
    pub id: i64,
    #[schema(min_length = 1, max_length = 255, example = "Cejl")]
    pub name: String,
    #[schema(
        required = true,
        format = Uri,
        max_length = 255,
        example = "https://example.com/stops/cejl.jpg"
    )]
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

/// The editable fields of a stop (body of create and update).
#[derive(Deserialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct StopInput {
    #[schema(min_length = 1, max_length = 255, example = "Cejl")]
    pub name: String,
    #[serde(default)]
    #[schema(
        format = Uri,
        max_length = 255,
        example = "https://example.com/stops/cejl.jpg"
    )]
    pub image_url: Option<String>,
    #[schema(example = true)]
    pub wheelchair_accessible: bool,
    #[schema(example = true)]
    pub has_shelter: bool,
    #[schema(example = false)]
    pub has_ticket_machine: bool,
}

impl StopInput {
    /// Normalises the input and checks the limits from the spec.
    fn validated(mut self) -> Result<Self, ApiError> {
        self.name = self.name.trim().to_owned();
        if self.name.is_empty() {
            return Err(ApiError::bad_request("`name` must not be empty"));
        }
        if self.name.chars().count() > MAX_LENGTH {
            return Err(ApiError::bad_request(
                "`name` must be at most 255 characters long",
            ));
        }

        // An empty string means "no image", same as null.
        self.image_url = self
            .image_url
            .map(|url| url.trim().to_owned())
            .filter(|url| !url.is_empty());
        if let Some(url) = &self.image_url {
            if url.chars().count() > MAX_LENGTH {
                return Err(ApiError::bad_request(
                    "`image_url` must be at most 255 characters long",
                ));
            }
            if !is_valid_image_url(url) {
                return Err(ApiError::bad_request(
                    "`image_url` must be an http(s) URL or a path starting with `/`",
                ));
            }
        }

        Ok(self)
    }
}

/// Accepts absolute http(s) URLs, plus root-relative paths such as
/// `/images/stops/adaExchange.png` (the seeded images served by the frontend).
fn is_valid_image_url(url: &str) -> bool {
    if url.chars().any(char::is_whitespace) {
        return false;
    }
    if url.len() > 255 {
        return false;
    }
    if url.starts_with('/') && !url.starts_with("//") {
        return true;
    }
    url::Url::parse(url).is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.has_host())
}

/// The `Error` schema: body of every error response.
#[derive(Serialize, ToSchema, Debug)]
#[schema(as = Error)]
#[serde(deny_unknown_fields)]
pub struct ErrorBody {
    #[schema(example = "Stop not found")]
    pub error: String,
}

/// An error response: a status code with an [`ErrorBody`].
#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }

    pub fn unauthorized() -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            message: "Missing or invalid administrator API key".to_owned(),
        }
    }

    fn not_found() -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: "Stop not found".to_owned(),
        }
    }

    fn invalid_id() -> Self {
        Self::bad_request("Invalid stop ID")
    }

    fn database(error: mongodb::error::Error) -> Self {
        tracing::error!(%error, "stops: database error");
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: "Database error".to_owned(),
        }
    }

    /// Like [`ApiError::database`], but a duplicate stop name is invalid input.
    fn write(error: mongodb::error::Error) -> Self {
        if is_duplicate_key(&error) {
            Self::bad_request("A stop with this name already exists")
        } else {
            Self::database(error)
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            error: self.message,
        };
        let mut response = (self.status, Json(body)).into_response();
        if self.status == StatusCode::UNAUTHORIZED {
            response.headers_mut().insert(
                header::WWW_AUTHENTICATE,
                header::HeaderValue::from_static("Bearer"),
            );
        }
        response
    }
}

/// Malformed JSON, a wrong content type, missing or unknown fields: all 400.
impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        Self::bad_request(rejection.body_text())
    }
}

fn is_duplicate_key(error: &mongodb::error::Error) -> bool {
    const DUPLICATE_KEY: i32 = 11000;
    match error.kind.as_ref() {
        ErrorKind::Write(WriteFailure::WriteError(error)) => error.code == DUPLICATE_KEY,
        ErrorKind::Command(error) => error.code == DUPLICATE_KEY,
        _ => false,
    }
}

/// Extracts the `{id}` path parameter: a positive integer, otherwise 400.
fn stop_id(path: Result<Path<i64>, PathRejection>) -> Result<i64, ApiError> {
    match path {
        Ok(Path(id)) if id >= 1 => Ok(id),
        _ => Err(ApiError::invalid_id()),
    }
}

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
        .map_err(ApiError::database)?
        .try_collect()
        .await
        .map_err(ApiError::database)?;

    Ok(Json(stops.into_iter().map(Stop::from).collect()))
}

#[utoipa::path(
    post,
    path = "/api/v1/stops",
    tag = "Stops",
    operation_id = "createStop",
    summary = "Create a new stop",
    request_body = StopInput,
    security(("AdminApiKey" = [])),
    responses(
        (status = 201, description = "Stop created successfully", body = Stop),
        (status = 400, description = "Invalid input data", body = ErrorBody),
        (status = 401, description = "Missing or invalid administrator API key", body = ErrorBody),
    )
)]
pub async fn create_stop(
    _: Admin,
    State(state): State<AppState>,
    input: Result<Json<StopInput>, JsonRejection>,
) -> Result<(StatusCode, Json<Stop>), ApiError> {
    let Json(input) = input?;
    let input = input.validated()?;
    let id = db::stops::next_id(&state.db)
        .await
        .map_err(ApiError::database)?;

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
    stops(&state)
        .insert_one(&stop)
        .await
        .map_err(ApiError::write)?;

    Ok((StatusCode::CREATED, Json(stop.into())))
}

#[utoipa::path(
    get,
    path = "/api/v1/stops/{id}",
    tag = "Stops",
    operation_id = "getStop",
    summary = "Get stop detail",
    params(("id" = i64, Path, description = "Stop ID", minimum = 1, example = 12)),
    responses(
        (status = 200, description = "Stop detail", body = Stop),
        (status = 400, description = "Invalid stop ID", body = ErrorBody),
        (status = 404, description = "Stop not found", body = ErrorBody),
    )
)]
pub async fn get_stop(
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<Json<Stop>, ApiError> {
    let id = stop_id(id)?;

    stops(&state)
        .find_one(doc! { "_id": id })
        .await
        .map_err(ApiError::database)?
        .map(|stop| Json(stop.into()))
        .ok_or_else(ApiError::not_found)
}

#[utoipa::path(
    put,
    path = "/api/v1/stops/{id}",
    tag = "Stops",
    operation_id = "updateStop",
    summary = "Update a stop",
    description = "Replaces the editable data of an existing stop. The complete StopInput object must be provided.",
    params(("id" = i64, Path, description = "Stop ID", minimum = 1, example = 12)),
    request_body = StopInput,
    security(("AdminApiKey" = [])),
    responses(
        (status = 200, description = "Stop updated successfully", body = Stop),
        (status = 400, description = "Invalid stop ID or input data", body = ErrorBody),
        (status = 401, description = "Missing or invalid administrator API key", body = ErrorBody),
        (status = 404, description = "Stop not found", body = ErrorBody),
    )
)]
pub async fn update_stop(
    _: Admin,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
    input: Result<Json<StopInput>, JsonRejection>,
) -> Result<Json<Stop>, ApiError> {
    let id = stop_id(id)?;
    let Json(input) = input?;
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
        .map_err(ApiError::write)?
        .map(|stop| Json(stop.into()))
        .ok_or_else(ApiError::not_found)
}

#[utoipa::path(
    delete,
    path = "/api/v1/stops/{id}",
    tag = "Stops",
    operation_id = "deleteStop",
    summary = "Delete a stop",
    params(("id" = i64, Path, description = "Stop ID", minimum = 1, example = 12)),
    security(("AdminApiKey" = [])),
    responses(
        (status = 204, description = "Stop deleted successfully"),
        (status = 400, description = "Invalid stop ID", body = ErrorBody),
        (status = 401, description = "Missing or invalid administrator API key", body = ErrorBody),
        (status = 404, description = "Stop not found", body = ErrorBody),
    )
)]
pub async fn delete_stop(
    _: Admin,
    State(state): State<AppState>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let id = stop_id(id)?;

    let result = stops(&state)
        .delete_one(doc! { "_id": id })
        .await
        .map_err(ApiError::database)?;

    if result.deleted_count == 0 {
        Err(ApiError::not_found())
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_urls() {
        assert!(is_valid_image_url("https://example.com/stops/cejl.jpg"));
        assert!(is_valid_image_url("http://example.com/a.png"));
        assert!(is_valid_image_url("/images/stops/adaExchange.png"));

        assert!(!is_valid_image_url("not a url"));
        assert!(!is_valid_image_url("example.com/a.png"));
        assert!(!is_valid_image_url("ftp://example.com/a.png"));
        assert!(!is_valid_image_url("javascript:alert(1)"));
        assert!(!is_valid_image_url("//evil.example/a.png"));
        assert!(!is_valid_image_url(
            "https://example.com/a000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.png"
        ));
    }
}
