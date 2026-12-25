use std::net::SocketAddr;

use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use mongodb::{Database, bson::doc};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tower_http::trace::TraceLayer;
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

mod api;
mod db;

use api::auth::AdminApiKeyScheme;

const DEFAULT_PORT: u16 = 8000;

#[derive(Serialize, ToSchema)]
struct Health {
    status: String,
}

#[utoipa::path(get, path = "/api/v1/health", responses((status = 200, description = "The app is running fine" , body = Health)))]
async fn get_health() -> Json<Health> {
    Json(Health {
        status: "ok".to_owned(),
    })
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
struct Team {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    #[schema(value_type = String)]
    id: Option<mongodb::bson::oid::ObjectId>,

    name: String,
    members: Vec<String>,
}

#[utoipa::path(get, path = "/api/v1/team", responses((status = 200, description = "Team found" , body = Team), (status = 404, description = "Team not found")))]
async fn get_team(State(state): State<AppState>) -> Result<Json<Team>, (StatusCode, String)> {
    let team = state
        .db
        .collection::<Team>(db::schema::TEAMS)
        .find_one(doc! { "name": db::seed::TEAM_NAME })
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "failed to load team");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database error".to_owned(),
            )
        })?;

    match team {
        Some(team) => Ok(Json(team)),
        None => Err((StatusCode::NOT_FOUND, "Could not find team".to_owned())),
    }
}

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        get_health,
        get_team,
        api::stops::get_stops,
        api::stops::create_stop,
        api::stops::get_stop,
        api::stops::update_stop,
        api::stops::delete_stop,
    ),
    components(schemas(Health, Team)),
    modifiers(&AdminApiKeyScheme),
    tags((name = "Stops", description = "Stop management"))
)]
struct ApiDoc;

fn port() -> u16 {
    std::env::var("PORT")
        .ok()
        .and_then(|port| port.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    match std::env::args().nth(1).as_deref() {
        // Prints the OpenAPI spec (used to generate the frontend API client).
        Some("openapi") => {
            println!("{}", ApiDoc::openapi().to_pretty_json()?);
            Ok(())
        }
        // Used by the Docker HEALTHCHECK (the runtime image has no curl).
        Some("healthcheck") => healthcheck().await,
        None | Some("serve") => serve().await,
        Some(other) => Err(format!(
            "unknown command `{other}` (expected serve, openapi or healthcheck)"
        )
        .into()),
    }
}

async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=debug".into()),
        )
        .init();

    let mongo_uri = std::env::var("MONGODB_URI").map_err(|_| "MONGODB_URI is not set")?;
    let client = db::connect(&mongo_uri).await?;
    let database = client.database(db::DATABASE_NAME);
    db::prepare(&database).await?;

    let app = Router::new()
        .route("/api/v1/health", get(get_health))
        .route("/api/v1/team", get(get_team))
        .route(
            "/api/v1/stops",
            get(api::stops::get_stops).post(api::stops::create_stop),
        )
        .route(
            "/api/v1/stops/{id}",
            get(api::stops::get_stop)
                .put(api::stops::update_stop)
                .delete(api::stops::delete_stop),
        )
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(TraceLayer::new_for_http())
        .with_state(AppState { db: database });

    let address = SocketAddr::from(([0, 0, 0, 0], port()));
    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!("API listening on http://{address}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

/// Resolves on Ctrl+C or SIGTERM (sent by `docker stop` and orchestrators).
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutting down");
}

async fn healthcheck() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port())).await?;
    stream
        .write_all(b"GET /api/v1/health HTTP/1.0\r\nHost: localhost\r\n\r\n")
        .await?;

    let mut response = String::new();
    stream.read_to_string(&mut response).await?;

    let status_line = response.lines().next().unwrap_or_default();
    if status_line.split_whitespace().nth(1) == Some("200") {
        Ok(())
    } else {
        Err(format!("unhealthy: {status_line}").into())
    }
}
