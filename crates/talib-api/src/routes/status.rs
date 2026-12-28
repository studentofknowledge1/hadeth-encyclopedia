//! `GET /v1/status`: what is open (content.db, the search index, user.db), the first-start build and the check of the
//! built data against its pack's sums; `POST
//! /v1/setup/start` starts that build. The content opens by itself once it is built: a client only polls the status.

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::error::{ApiError, ErrorBody};
use crate::routes::body;
use crate::state::{AppState, Integrity, Setup};

/// What the app has open, and the first-start build.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Status {
    /// the app's version
    pub version: &'static str,
    /// the build: `r<commits>.g<commit>` of the git tree it was built from (scripts/build.sh's `TALIB_BUILD`, the
    /// version with it is `0.7.3.r812.g9ff8cd7`); null when the build gave none
    pub build: Option<&'static str>,
    /// content.db is open: the content routes answer
    pub content: bool,
    /// the search index is open: `POST /v1/search` answers
    pub search: bool,
    /// the index is being opened in the background
    pub search_pending: bool,
    /// why the index could not be opened
    pub search_error: Option<String>,
    /// user.db is open: the user data routes answer
    pub user: bool,
    /// why user.db could not be opened at start (the app runs without it)
    pub user_error: Option<String>,
    /// user.db was written by a newer version of the app: it is not opened and stays as it is (`user_error` too)
    pub user_newer: bool,
    /// the first-start build of the shipped data
    pub setup: Setup,
    /// the check of the built data against the sums its pack recorded (at every start, in the background); null when
    /// there is nothing to check (the content given by the environment, nothing built yet, an earlier pack)
    pub integrity: Option<Integrity>,
}

/// What the app has open, how far the first-start build is, and whether the built data matches its record.
#[utoipa::path(get, path = "/v1/status", operation_id = "get_status", tag = "app", responses(
    (status = 200, description = "What is open", body = Status),
))]
pub async fn get(State(state): State<AppState>) -> Json<Status> {
    let o = state.opened();
    Json(Status {
        version: env!("CARGO_PKG_VERSION"),
        build: option_env!("TALIB_BUILD").filter(|b| !b.is_empty()),
        content: o.content,
        search: o.search,
        search_pending: o.search_pending,
        search_error: o.search_error,
        user: o.user,
        user_error: o.user_error,
        user_newer: o.user_newer,
        setup: state.setup(),
        integrity: state.integrity(),
    })
}

/// An empty body: `{}`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

/// Starts building the shipped data in the background (the first start); `GET /v1/status` tells how far, and the
/// content opens when it is built. A second start while it runs joins it. user.db is never touched.
#[utoipa::path(post, path = "/v1/setup/start", operation_id = "start_setup", tag = "app", request_body = Empty,
    responses(
        (status = 202, description = "Building (or joined the build running)", body = Status),
        (status = 400, description = "Not `{}`", body = ErrorBody),
        (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
        (status = 500, description = "Nothing to build (the content is given) or the packed data is missing", body = ErrorBody),
    ))]
pub async fn start_setup(
    State(state): State<AppState>,
    req: Result<Json<Empty>, JsonRejection>,
) -> Result<(StatusCode, Json<Status>), ApiError> {
    body(req)?;
    state.start_setup()?;
    Ok((StatusCode::ACCEPTED, get(State(state)).await))
}
