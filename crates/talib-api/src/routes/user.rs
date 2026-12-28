//! The user's data in user.db: comment categories, comments on texts, saved search scopes; the export of all of it,
//! and its return from a backup. A delete is `POST …/delete`.

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use talib_core::userdb::{Backup, Category, Comment, Scope};
use utoipa::{IntoParams, ToSchema};

use crate::error::{ApiError, ErrorBody};
use crate::loopback::Loopback;
use crate::routes::{Q, body};
use crate::state::AppState;

/// A record of user.db by its id: the one deleted, added or changed.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordId {
    pub id: i64,
}

/// A new comment category.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewCategory {
    /// the category it is under; none at the top
    #[serde(default)]
    pub parent: Option<i64>,
    /// a name no other category has (compared without the spaces around it, which are not kept)
    pub name: String,
}

/// A category's new name.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CategoryChange {
    pub id: i64,
    /// a name no other category has, or its own (compared without the spaces around it, which are not kept)
    pub name: String,
}

/// Where a category goes.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CategoryMove {
    pub id: i64,
    /// the category it goes under (not itself, nor one it holds); null or left out: to the top
    #[serde(default)]
    pub parent: Option<i64>,
}

/// A new comment on a text.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewComment {
    /// its category (one that exists)
    pub category: i64,
    /// the text (node) it is about
    pub node_id: i64,
    pub label: String,
    pub body: String,
}

/// A comment's new label and body, and the category it moves to.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CommentChange {
    pub id: i64,
    /// the category it moves to (one that exists); left out, it stays in its own (a comment is always in one)
    #[serde(default)]
    pub category: Option<i64>,
    pub label: String,
    pub body: String,
}

/// A new search scope.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewScope {
    /// a name no other scope has (compared without the spaces around it, which are not kept)
    pub name: String,
    pub book_kind: i64,
    /// the books it holds, as the window writes it
    pub definition: String,
}

/// A scope's new name and books.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeChange {
    pub id: i64,
    /// a name no other scope has, or its own (compared without the spaces around it, which are not kept)
    pub name: String,
    pub book_kind: i64,
    /// the books it holds, as the window writes it
    pub definition: String,
}

/// A file written on this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct WrittenFile {
    /// where it is
    pub path: String,
}

/// The texts whose comments are asked.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct NodeParam {
    /// the text's (node's) id
    pub node: i64,
}

fn deleted(gone: bool, what: &str, id: i64) -> Result<Json<RecordId>, ApiError> {
    if gone {
        Ok(Json(RecordId { id }))
    } else {
        Err(ApiError::NotFound(format!("no {what} {id}")))
    }
}

/// The comment categories.
#[utoipa::path(get, path = "/v1/user/categories", operation_id = "get_categories", tag = "user data", responses(
    (status = 200, description = "The categories", body = [Category]),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn categories(State(state): State<AppState>) -> Result<Json<Vec<Category>>, ApiError> {
    Ok(Json(state.with_user(|u| Ok(u.categories()?)).await?))
}

/// Adds a comment category.
#[utoipa::path(post, path = "/v1/user/categories", operation_id = "add_category", tag = "user data",
    request_body = NewCategory, responses(
    (status = 201, description = "Added: its id", body = RecordId),
    (status = 400, description = "Not a category", body = ErrorBody),
    (status = 409, description = "Another category has its name (`name_taken`), or its parent does not exist (`conflict`)", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn add_category(
    State(state): State<AppState>,
    req: Result<Json<NewCategory>, JsonRejection>,
) -> Result<(StatusCode, Json<RecordId>), ApiError> {
    let c = body(req)?;
    let id = state
        .with_user(move |u| Ok(u.add_category(c.parent, &c.name)?))
        .await?;
    Ok((StatusCode::CREATED, Json(RecordId { id })))
}

/// Renames a comment category. Its own name is allowed (also where categories of that name were already there, as
/// an earlier version's import may have brought them); another category's is refused.
#[utoipa::path(post, path = "/v1/user/categories/update", operation_id = "rename_category", tag = "user data",
    request_body = CategoryChange, responses(
    (status = 200, description = "Renamed", body = RecordId),
    (status = 400, description = "Not a category's new name", body = ErrorBody),
    (status = 404, description = "No such category", body = ErrorBody),
    (status = 409, description = "Another category has the name (`name_taken`)", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn rename_category(
    State(state): State<AppState>,
    req: Result<Json<CategoryChange>, JsonRejection>,
) -> Result<Json<RecordId>, ApiError> {
    let c = body(req)?;
    let id = c.id;
    deleted(
        state
            .with_user(move |u| Ok(u.rename_category(c.id, &c.name)?))
            .await?,
        "category",
        id,
    )
}

/// Moves a comment category, with the categories and comments it holds, under another or to the top. Under itself or
/// under one it holds is refused (`cycle`).
#[utoipa::path(post, path = "/v1/user/categories/move", operation_id = "move_category", tag = "user data",
    request_body = CategoryMove, responses(
    (status = 200, description = "Moved", body = RecordId),
    (status = 400, description = "Not a category's move", body = ErrorBody),
    (status = 404, description = "No such category", body = ErrorBody),
    (status = 409, description = "Under itself or one it holds (`cycle`), or the parent does not exist (`conflict`)", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn move_category(
    State(state): State<AppState>,
    req: Result<Json<CategoryMove>, JsonRejection>,
) -> Result<Json<RecordId>, ApiError> {
    let c = body(req)?;
    let id = c.id;
    deleted(
        state
            .with_user(move |u| Ok(u.move_category(c.id, c.parent)?))
            .await?,
        "category",
        id,
    )
}

/// Deletes a category with the categories and comments it holds.
#[utoipa::path(post, path = "/v1/user/categories/delete", operation_id = "delete_category", tag = "user data",
    request_body = RecordId, responses(
    (status = 200, description = "Deleted", body = RecordId),
    (status = 404, description = "No such category", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn delete_category(
    State(state): State<AppState>,
    req: Result<Json<RecordId>, JsonRejection>,
) -> Result<Json<RecordId>, ApiError> {
    let RecordId { id } = body(req)?;
    deleted(
        state.with_user(move |u| Ok(u.delete_category(id)?)).await?,
        "category",
        id,
    )
}

/// The comments on a text.
#[utoipa::path(get, path = "/v1/user/comments", operation_id = "get_comments", tag = "user data", params(NodeParam),
    responses(
    (status = 200, description = "Its comments", body = [Comment]),
    (status = 400, description = "No node", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn comments(
    State(state): State<AppState>,
    Q(p): Q<NodeParam>,
) -> Result<Json<Vec<Comment>>, ApiError> {
    Ok(Json(
        state.with_user(move |u| Ok(u.comments_of(p.node)?)).await?,
    ))
}

/// Adds a comment on a text. With it is kept what tells the text without its id (`text`), where content.db has it.
#[utoipa::path(post, path = "/v1/user/comments", operation_id = "add_comment", tag = "user data",
    request_body = NewComment, responses(
    (status = 201, description = "Added: its id", body = RecordId),
    (status = 400, description = "Not a comment", body = ErrorBody),
    (status = 409, description = "Its category does not exist", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn add_comment(
    State(state): State<AppState>,
    req: Result<Json<NewComment>, JsonRejection>,
) -> Result<(StatusCode, Json<RecordId>), ApiError> {
    let c = body(req)?;
    let text = state.text_ref(c.node_id).await;
    let id = state
        .with_user(move |u| {
            Ok(u.add_comment(c.category, c.node_id, &c.label, &c.body, text.as_ref())?)
        })
        .await?;
    Ok((StatusCode::CREATED, Json(RecordId { id })))
}

/// Changes a comment's label and body, and moves it to another category when one is given.
#[utoipa::path(post, path = "/v1/user/comments/update", operation_id = "update_comment", tag = "user data",
    request_body = CommentChange, responses(
    (status = 200, description = "Changed", body = RecordId),
    (status = 400, description = "Not a comment's change", body = ErrorBody),
    (status = 404, description = "No such comment", body = ErrorBody),
    (status = 409, description = "The category it moves to does not exist (`conflict`)", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn update_comment(
    State(state): State<AppState>,
    req: Result<Json<CommentChange>, JsonRejection>,
) -> Result<Json<RecordId>, ApiError> {
    let c = body(req)?;
    let id = c.id;
    deleted(
        state
            .with_user(move |u| Ok(u.update_comment(c.id, c.category, &c.label, &c.body)?))
            .await?,
        "comment",
        id,
    )
}

/// Deletes a comment.
#[utoipa::path(post, path = "/v1/user/comments/delete", operation_id = "delete_comment", tag = "user data",
    request_body = RecordId, responses(
    (status = 200, description = "Deleted", body = RecordId),
    (status = 404, description = "No such comment", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn delete_comment(
    State(state): State<AppState>,
    req: Result<Json<RecordId>, JsonRejection>,
) -> Result<Json<RecordId>, ApiError> {
    let RecordId { id } = body(req)?;
    deleted(
        state.with_user(move |u| Ok(u.delete_comment(id)?)).await?,
        "comment",
        id,
    )
}

/// The saved search scopes.
#[utoipa::path(get, path = "/v1/user/scopes", operation_id = "get_scopes", tag = "user data", responses(
    (status = 200, description = "The scopes", body = [Scope]),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn scopes(State(state): State<AppState>) -> Result<Json<Vec<Scope>>, ApiError> {
    Ok(Json(state.with_user(|u| Ok(u.scopes()?)).await?))
}

/// Saves a search scope.
#[utoipa::path(post, path = "/v1/user/scopes", operation_id = "add_scope", tag = "user data",
    request_body = NewScope, responses(
    (status = 201, description = "Saved: its id", body = RecordId),
    (status = 400, description = "Not a scope", body = ErrorBody),
    (status = 409, description = "Another scope has its name (`name_taken`)", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn add_scope(
    State(state): State<AppState>,
    req: Result<Json<NewScope>, JsonRejection>,
) -> Result<(StatusCode, Json<RecordId>), ApiError> {
    let s = body(req)?;
    let id = state
        .with_user(move |u| Ok(u.add_scope(&s.name, s.book_kind, &s.definition)?))
        .await?;
    Ok((StatusCode::CREATED, Json(RecordId { id })))
}

/// Changes a search scope's name and books. Its own name is allowed; another scope's is refused.
#[utoipa::path(post, path = "/v1/user/scopes/update", operation_id = "update_scope", tag = "user data",
    request_body = ScopeChange, responses(
    (status = 200, description = "Changed", body = RecordId),
    (status = 400, description = "Not a scope's change", body = ErrorBody),
    (status = 404, description = "No such scope", body = ErrorBody),
    (status = 409, description = "Another scope has the name (`name_taken`)", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn update_scope(
    State(state): State<AppState>,
    req: Result<Json<ScopeChange>, JsonRejection>,
) -> Result<Json<RecordId>, ApiError> {
    let s = body(req)?;
    let id = s.id;
    deleted(
        state
            .with_user(move |u| Ok(u.update_scope(s.id, &s.name, s.book_kind, &s.definition)?))
            .await?,
        "scope",
        id,
    )
}

/// Deletes a search scope.
#[utoipa::path(post, path = "/v1/user/scopes/delete", operation_id = "delete_scope", tag = "user data",
    request_body = RecordId, responses(
    (status = 200, description = "Deleted", body = RecordId),
    (status = 404, description = "No such scope", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn delete_scope(
    State(state): State<AppState>,
    req: Result<Json<RecordId>, JsonRejection>,
) -> Result<Json<RecordId>, ApiError> {
    let RecordId { id } = body(req)?;
    deleted(
        state.with_user(move |u| Ok(u.delete_scope(id)?)).await?,
        "scope",
        id,
    )
}

/// Everything in user.db: the categories, comments, scopes, settings (the loopback server's left out) and the log
/// of the imports of earlier versions.
#[utoipa::path(get, path = "/v1/user/export", operation_id = "export_user_data", tag = "user data", responses(
    (status = 200, description = "The user's data", body = Backup),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn export(State(state): State<AppState>) -> Result<Json<Backup>, ApiError> {
    let mut all = state.with_user(|u| Ok(u.backup()?)).await?;
    all.settings.retain(|k, _| !Loopback::is_key(k));
    Ok(Json(all))
}

/// Replaces everything in user.db with a backup, as `GET /v1/user/export` gives it, in one transaction: on a failure
/// nothing changes. The loopback server's setting stays as it is (a backup's is ignored, as the export leaves it out).
/// A backup may be up to 256 MB (every other body, 2 MB). A comment without what tells its text (a backup of a version up
/// to 0.8.3) gets it from content.db.
#[utoipa::path(post, path = "/v1/user/restore", operation_id = "restore_user_data", tag = "user data",
    request_body = Backup, responses(
    (status = 200, description = "The user's data, now the backup's", body = Backup),
    (status = 400, description = "Not a backup, or larger than 256 MB", body = ErrorBody),
    (status = 409, description = "A backup whose records do not fit together (a comment in a category it does not have)", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 503, description = "user.db is not open", body = ErrorBody),
))]
pub async fn restore(
    State(state): State<AppState>,
    req: Result<Json<Backup>, JsonRejection>,
) -> Result<Json<Backup>, ApiError> {
    let mut backup = body(req)?;
    backup.settings.retain(|k, _| !Loopback::is_key(k));
    state
        .with_user(move |u| {
            for key in Loopback::KEYS {
                if let Some(value) = u.setting(key)? {
                    backup.settings.insert(key.to_owned(), value);
                }
            }
            Ok(u.restore(&backup)?)
        })
        .await?;
    state.fill_comments().await;
    let mut all = state.with_user(|u| Ok(u.backup()?)).await?;
    all.settings.retain(|k, _| !Loopback::is_key(k));
    Ok(Json(all))
}

/// Keeps a backup in the folder `backups` beside user.db, as the window does with the present data before it restores
/// another: `before-restore-<UTC time>.json`, a file of its own each time.
#[utoipa::path(post, path = "/v1/user/keep", operation_id = "keep_user_data", tag = "user data",
    request_body = Backup, responses(
    (status = 200, description = "Kept: the file", body = WrittenFile),
    (status = 400, description = "Not a backup, or larger than 256 MB", body = ErrorBody),
    (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
    (status = 500, description = "The file could not be written", body = ErrorBody),
))]
pub async fn keep(
    State(state): State<AppState>,
    req: Result<Json<Backup>, JsonRejection>,
) -> Result<Json<WrittenFile>, ApiError> {
    let backup = body(req)?;
    let path = state.keep_backup(backup).await?;
    Ok(Json(WrittenFile {
        path: path.display().to_string(),
    }))
}
