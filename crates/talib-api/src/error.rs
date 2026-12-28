//! The API's errors and the one place they become responses: a status and `{"error", "message"}`.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

/// What a request can fail on.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    /// nothing has this id, or no route this path
    #[error("{0}")]
    NotFound(String),
    /// the route exists, not with this method
    #[error("{0}")]
    MethodNotAllowed(String),
    /// the request is malformed: a path or query value of the wrong type, a body that is not the JSON asked for
    #[error("{0}")]
    BadRequest(String),
    /// the app has not set up its API yet (the custom URI scheme, in the first moments of a launch)
    #[error("the app is starting; ask again in a moment")]
    Starting,
    /// no content.db is open: the first-start build has not run or not finished (`GET /v1/status`)
    #[error("no content.db is open")]
    NoContent,
    /// the search index is not open (yet): it opens in the background after content.db
    #[error("no search index is open")]
    NoSearch,
    /// user.db is not open (it could not be opened at start), with the reason
    #[error("{0}")]
    UserClosed(String),
    /// user.db was written by a newer version of the app: it is not opened and stays as it is
    #[error("{0}")]
    UserNewer(String),
    /// user.db could not be read or written
    #[error("{0}")]
    User(String),
    /// the search failed
    #[error("{0}")]
    Search(String),
    /// the first-start build could not start
    #[error("{0}")]
    Setup(String),
    /// content.db could not be read
    #[error("{0}")]
    Content(String),
    /// content.db is damaged (SQLite's `SQLITE_CORRUPT` or `SQLITE_NOTADB`): built data is then built again
    #[error("{0}")]
    Damaged(String),
    /// a loopback request whose Host is not 127.0.0.1 or localhost on the server's port
    #[error("the Host must be 127.0.0.1:{0} or localhost:{0}")]
    ForbiddenHost(u16),
    /// a request to the app's scheme from a page that is not the app's own window (stage 2's custom URI scheme)
    #[error("the Origin {0} is not the app's window")]
    ForbiddenOrigin(String),
    /// a write that is not `Content-Type: application/json`
    #[error("a write must be Content-Type: application/json")]
    UnsupportedMediaType,
    /// the change cannot be made as asked (a port already in use; a category that does not exist)
    #[error("{0}")]
    Conflict(String),
    /// another category (or scope) already has the name asked for, both trimmed
    #[error("{0}")]
    NameTaken(String),
    /// a category moved under itself or under one of the categories it holds
    #[error("{0}")]
    Cycle(String),
    /// anything else that should not happen
    #[error("internal error: {0}")]
    Internal(String),
}

/// An error's body.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ErrorBody {
    /// a stable code: `not_found` 404 (no such id or route), `method_not_allowed` 405, `bad_request` 400 (a malformed
    /// request), `starting` 503 (the app is setting up its API), `no_content` 503 (content.db is not open yet),
    /// `no_search` 503 (the search index is not open yet), `user` (503: user.db is not open; 500: it failed),
    /// `user_newer` 503 (user.db was written by a newer version of the app: it is not opened and stays as it is),
    /// `search` 500 (the search failed), `setup` 500 (the first-start build cannot start), `content` 500 (content.db
    /// failed), `damaged` 503 (content.db is damaged: built data is being built again, `GET /v1/status`), `forbidden_host` 403, `forbidden_origin` 403, `unsupported_media_type` 415, `conflict` 409 (a port in
    /// use, an unknown category), `name_taken` 409 (another category or scope has the name, compared trimmed), `cycle` 409 (a category moved
    /// under itself or one it holds), `internal`
    /// 500
    pub error: &'static str,
    /// what happened, in English
    pub message: String,
}

impl ApiError {
    fn status_and_code(&self) -> (StatusCode, &'static str) {
        match self {
            ApiError::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
            ApiError::MethodNotAllowed(_) => (StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed"),
            ApiError::BadRequest(_) => (StatusCode::BAD_REQUEST, "bad_request"),
            ApiError::Starting => (StatusCode::SERVICE_UNAVAILABLE, "starting"),
            ApiError::NoContent => (StatusCode::SERVICE_UNAVAILABLE, "no_content"),
            ApiError::NoSearch => (StatusCode::SERVICE_UNAVAILABLE, "no_search"),
            ApiError::UserClosed(_) => (StatusCode::SERVICE_UNAVAILABLE, "user"),
            ApiError::UserNewer(_) => (StatusCode::SERVICE_UNAVAILABLE, "user_newer"),
            ApiError::User(_) => (StatusCode::INTERNAL_SERVER_ERROR, "user"),
            ApiError::Search(_) => (StatusCode::INTERNAL_SERVER_ERROR, "search"),
            ApiError::Setup(_) => (StatusCode::INTERNAL_SERVER_ERROR, "setup"),
            ApiError::Content(_) => (StatusCode::INTERNAL_SERVER_ERROR, "content"),
            ApiError::Damaged(_) => (StatusCode::SERVICE_UNAVAILABLE, "damaged"),
            ApiError::ForbiddenHost(_) => (StatusCode::FORBIDDEN, "forbidden_host"),
            ApiError::ForbiddenOrigin(_) => (StatusCode::FORBIDDEN, "forbidden_origin"),
            ApiError::UnsupportedMediaType => {
                (StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported_media_type")
            }
            ApiError::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            ApiError::NameTaken(_) => (StatusCode::CONFLICT, "name_taken"),
            ApiError::Cycle(_) => (StatusCode::CONFLICT, "cycle"),
            ApiError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        }
    }

    /// The error as a plain HTTP response, its body already serialized (the custom URI scheme's).
    #[must_use]
    pub fn into_http(self) -> http::Response<Vec<u8>> {
        let (status, error) = self.status_and_code();
        let body = ErrorBody {
            error,
            message: self.to_string(),
        };
        // serializing a struct of two strings cannot fail; were it to, the status still says it
        let mut res = http::Response::new(serde_json::to_vec(&body).unwrap_or_default());
        *res.status_mut() = status;
        res.headers_mut().insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static("application/json"),
        );
        res
    }
}

impl From<rusqlite::Error> for ApiError {
    /// A read of a damaged content.db is `damaged`; any other failure `content`.
    fn from(e: rusqlite::Error) -> Self {
        match e.sqlite_error_code() {
            Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase) => {
                ApiError::Damaged(e.to_string())
            }
            _ => ApiError::Content(e.to_string()),
        }
    }
}

impl ApiError {
    /// Whether a failure of a content read says content.db is damaged: `damaged`, or SQLite's words for it in an
    /// error that carried them as text (a search's reads of content.db, a core error that wrapped SQLite's).
    #[must_use]
    pub fn is_damage(&self) -> bool {
        match self {
            ApiError::Damaged(_) => true,
            ApiError::Content(m) | ApiError::Search(m) | ApiError::Internal(m) => {
                m.contains("database disk image is malformed")
                    || m.contains("file is not a database")
            }
            _ => false,
        }
    }
}

impl From<talib_core::userdb::UserDbError> for ApiError {
    /// A name in use is `name_taken`; a category moved under itself or one it holds `cycle`; a constraint of user.db (a comment in a category that does not exist) is a
    /// conflict.
    fn from(e: talib_core::userdb::UserDbError) -> Self {
        use talib_core::userdb::UserDbError;
        match &e {
            UserDbError::NameTaken { .. } => ApiError::NameTaken(e.to_string()),
            UserDbError::Cycle { .. } => ApiError::Cycle(e.to_string()),
            UserDbError::Sqlite(rusqlite::Error::SqliteFailure(f, _))
                if f.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                ApiError::Conflict(e.to_string())
            }
            _ => ApiError::User(e.to_string()),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error) = self.status_and_code();
        (
            status,
            Json(ErrorBody {
                error,
                message: self.to_string(),
            }),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::ffi;
    use talib_core::userdb::UserDbError;

    fn failed(code: std::ffi::c_int) -> UserDbError {
        UserDbError::Sqlite(rusqlite::Error::SqliteFailure(ffi::Error::new(code), None))
    }

    // a constraint (a comment in a category that does not exist) is the person's 409; any other failure of user.db (read-only, full) a 500
    #[test]
    fn only_a_constraint_of_user_db_is_a_conflict() {
        assert!(matches!(
            ApiError::from(failed(ffi::SQLITE_CONSTRAINT)),
            ApiError::Conflict(_)
        ));
        for code in [ffi::SQLITE_READONLY, ffi::SQLITE_FULL] {
            assert!(matches!(ApiError::from(failed(code)), ApiError::User(_)));
        }
    }

    // SQLite's two codes of a damaged file are `damaged`, whatever the extended code; other failures stay `content`
    #[test]
    fn a_damaged_content_db_is_told_apart() {
        let sqlite = |code| rusqlite::Error::SqliteFailure(ffi::Error::new(code), None);
        for code in [
            ffi::SQLITE_CORRUPT,
            ffi::SQLITE_NOTADB,
            ffi::SQLITE_CORRUPT_INDEX,
        ] {
            let e = ApiError::from(sqlite(code));
            assert!(matches!(e, ApiError::Damaged(_)), "{code}: {e:?}");
            assert_eq!(
                e.status_and_code(),
                (StatusCode::SERVICE_UNAVAILABLE, "damaged")
            );
            assert!(e.is_damage());
        }
        for code in [ffi::SQLITE_IOERR, ffi::SQLITE_BUSY, ffi::SQLITE_READONLY] {
            let e = ApiError::from(sqlite(code));
            assert!(matches!(e, ApiError::Content(_)), "{code}: {e:?}");
            assert!(!e.is_damage());
        }
        assert!(ApiError::Search("sqlite: database disk image is malformed".into()).is_damage());
        assert!(ApiError::Content("file is not a database".into()).is_damage());
        assert!(!ApiError::Search("bad pattern".into()).is_damage());
        // user.db's own damage is not the content's
        assert!(!ApiError::User("database disk image is malformed".into()).is_damage());
    }

    // a name in use has its own code, so the window can say it in its words
    #[test]
    fn a_name_in_use_is_a_409_of_its_own() {
        let e = ApiError::from(UserDbError::NameTaken {
            kind: "category",
            name: "تصنيف".into(),
        });
        assert!(matches!(e, ApiError::NameTaken(_)));
        assert_eq!(e.status_and_code(), (StatusCode::CONFLICT, "name_taken"));
        assert_eq!(e.to_string(), "a category named «تصنيف» already exists");
    }

    // a category moved under itself or one it holds has its own code too
    #[test]
    fn a_cycle_is_a_409_of_its_own() {
        let e = ApiError::from(UserDbError::Cycle { id: 1, parent: 2 });
        assert!(matches!(e, ApiError::Cycle(_)));
        assert_eq!(e.status_and_code(), (StatusCode::CONFLICT, "cycle"));
        assert_eq!(
            e.to_string(),
            "category 1 cannot go under category 2: it is that category or holds it"
        );
    }
}
