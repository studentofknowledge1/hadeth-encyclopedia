//! `GET /v1/trail`: the trail of a problem report («بلّغ عن مشكلة»): the last calls to the content, in
//! order, with the app's version and build and the record of its data. Replayed on an app of the same version over the
//! same data, the calls give the answers the person saw, which is how a problem is reproduced.
//!
//! It holds nothing of the person's own: only the content routes are recorded (the books, the texts, the hadith and
//! their services, the narrators, the scholars, the catalog and the search), and those never read user.db. The user's
//! routes (`/v1/user/*`: comments, categories, scopes, export and restore), the settings, the status, the setup and the
//! trail itself are left out, being the person's data or not needed for a replay; the search history and the texts
//! read lately are the window's own (its storage) and never reach the API. What the person searched for and opened
//! is in it: that is the activity a report replays, and the settings say so. The calls of another program on
//! 127.0.0.1 (the loopback server, when the person turns it on) are content calls too, and kept with the window's.
//! The trail is in memory only: it starts empty at each start and is never written anywhere.

use axum::Json;
use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

use crate::error::ApiError;
use crate::state::{AppState, Integrity};

/// The largest body a recorded call may have: axum's own limit of a JSON body (2 MB), which the search's keeps.
const BODY_LIMIT: usize = 2 << 20;

/// A content call, as made: enough to make it again.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Call {
    /// `GET`, or `POST` for the search
    pub method: String,
    /// the path with its query, `/v1/nodes/10?limit=20`
    pub path: String,
    /// the body of a POST as it was sent (the search's criteria, JSON text), null for a GET
    pub body: Option<String>,
}

/// What the person saw, to copy into a report: replaying `calls` on an app of the same `version` and `build` over the
/// data `integrity` names gives the same answers.
#[derive(Debug, Serialize, ToSchema)]
pub struct Trail {
    /// the app's version
    pub version: &'static str,
    /// the build (`GET /v1/status`'s), null when the build gave none
    pub build: Option<&'static str>,
    /// the built data's record (`GET /v1/status`'s: the upstream content.db's sha256, checked at start against the
    /// built files' sums); null when there is none (the content given by the environment, nothing built yet)
    pub integrity: Option<Integrity>,
    /// the last content calls (at most 100), the oldest first
    pub calls: Vec<Call>,
}

/// The trail of the last content calls, ready to copy into a report.
#[utoipa::path(get, path = "/v1/trail", operation_id = "get_trail", tag = "app", responses(
    (status = 200, description = "The trail", body = Trail),
))]
pub async fn get(State(state): State<AppState>) -> Json<Trail> {
    Json(Trail {
        version: env!("CARGO_PKG_VERSION"),
        build: option_env!("TALIB_BUILD").filter(|b| !b.is_empty()),
        integrity: state.integrity(),
        calls: state.trail(),
    })
}

/// The middleware around the content routes: keeps each call in the trail once answered, a POST with its JSON body,
/// unless the answer is a 503 (the data not ready: starting, being built, the index opening, damaged), which a replay
/// on the data ready would answer otherwise.
pub(crate) async fn record(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req
        .uri()
        .path_and_query()
        .map_or_else(|| req.uri().path().to_owned(), |p| p.as_str().to_owned());
    let (req, body) = if method == Method::POST {
        let (parts, bytes) = req.into_parts();
        let Ok(bytes) = to_bytes(bytes, BODY_LIMIT).await else {
            return ApiError::BadRequest(format!("the body is over {BODY_LIMIT} bytes"))
                .into_response();
        };
        let body = String::from_utf8(bytes.to_vec()).ok();
        (Request::from_parts(parts, Body::from(bytes)), body)
    } else {
        (req, None)
    };
    let res = next.run(req).await;
    if res.status() != StatusCode::SERVICE_UNAVAILABLE {
        state.record(Call {
            method: method.to_string(),
            path,
            body,
        });
    }
    res
}
