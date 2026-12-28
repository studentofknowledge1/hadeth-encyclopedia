//! `GET` and `POST /v1/settings`: the user's settings in user.db: the loopback server's, which takes effect at once.
//! The interface's own preferences stay in the window's storage.

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::error::{ApiError, ErrorBody};
use crate::loopback::Loopback;
use crate::state::AppState;

/// The user's settings.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Settings {
    /// the API on 127.0.0.1 for other programs
    pub loopback: LoopbackSetting,
}

/// The API on 127.0.0.1 for other programs: off by default, on a port the user can change.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, ToSchema)]
pub struct LoopbackSetting {
    /// whether it is turned on
    pub enabled: bool,
    /// on which port of 127.0.0.1 (28462 by default)
    pub port: u16,
    /// whether it listens now: false when it is off, and when it is on but its port could not be listened on as the
    /// app started (another program had it)
    pub running: bool,
}

/// A change of settings: what is left out stays.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SettingsChange {
    /// the loopback server's
    #[serde(default)]
    pub loopback: Option<LoopbackChange>,
}

/// A change of the loopback server's setting: what is left out stays.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LoopbackChange {
    /// on or off
    #[serde(default)]
    pub enabled: Option<bool>,
    /// the port, 1 to 65535
    #[serde(default)]
    pub port: Option<u16>,
}

async fn settings(l: Loopback, state: &AppState) -> Settings {
    Settings {
        loopback: LoopbackSetting {
            enabled: l.enabled,
            port: l.port,
            running: state.loopback().address().await.is_some(),
        },
    }
}

/// The user's settings.
#[utoipa::path(get, path = "/v1/settings", operation_id = "get_settings", tag = "settings", responses(
    (status = 200, description = "The settings", body = Settings),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn get(State(state): State<AppState>) -> Result<Json<Settings>, ApiError> {
    let setting = state.with_user(|u| Loopback::read(u)).await?;
    Ok(Json(settings(setting, &state).await))
}

/// Changes the user's settings (written to user.db); what the change leaves out stays. A change of the loopback
/// server takes effect at once, even when sent through the loopback server itself: saved, the old port closed, the
/// new one listening, then the answer.
#[utoipa::path(post, path = "/v1/settings", operation_id = "set_settings", tag = "settings",
    request_body = SettingsChange, responses(
    (status = 200, description = "The settings as changed", body = Settings),
    (status = 400, description = "Not a change of settings, or port 0", body = ErrorBody),
    (status = 409, description = "The port cannot be listened on; nothing changed", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn post(
    State(state): State<AppState>,
    change: Result<Json<SettingsChange>, JsonRejection>,
) -> Result<Json<Settings>, ApiError> {
    let change = crate::routes::body(change)?;
    if change.loopback.as_ref().is_some_and(|l| l.port == Some(0)) {
        return Err(ApiError::BadRequest("the port is 1 to 65535".into()));
    }
    // read, merged, saved and applied under one lock; the server never waits on this request
    let setting = state
        .loopback()
        .update(&state, |mut setting| {
            if let Some(l) = change.loopback {
                setting.enabled = l.enabled.unwrap_or(setting.enabled);
                setting.port = l.port.unwrap_or(setting.port);
            }
            Ok(setting)
        })
        .await?;
    Ok(Json(settings(setting, &state).await))
}
