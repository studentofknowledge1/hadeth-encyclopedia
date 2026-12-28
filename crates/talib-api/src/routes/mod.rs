//! The /v1 routes, each with its OpenAPI description; the extractors that turn a malformed path, query or body into
//! the one error body; the path parameters, named so that a book id and a node id cannot be swapped.

pub mod books;
pub mod catalog;
pub mod hadith;
pub mod narrators;
pub mod nodes;
pub mod scholars;
pub mod search;
pub mod settings;
pub mod status;
pub mod trail;
pub mod user;

use std::borrow::Cow;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequestParts, Path, Query};
use axum::http::request::Parts;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use utoipa::IntoParams;

use crate::error::{ApiError, ErrorBody};

/// How a read of content.db fails.
#[derive(utoipa::IntoResponses)]
pub enum ReadErrors {
    /// a path or query value missing or of the wrong type
    #[response(
        status = 400,
        description = "A path or query value missing or of the wrong type"
    )]
    BadRequest(ErrorBody),
    /// content.db could not be read
    #[response(status = 500, description = "content.db could not be read")]
    Content(ErrorBody),
    /// content.db is not open yet
    #[response(
        status = 503,
        description = "content.db is not open yet (`GET /v1/status`)"
    )]
    NoContent(ErrorBody),
}

/// How a read of one record of content.db fails: as [`ReadErrors`], or no such record.
#[derive(utoipa::IntoResponses)]
pub enum LookupErrors {
    /// nothing has this id
    #[response(status = 404, description = "Nothing has this id")]
    NotFound(ErrorBody),
    /// a path or query value missing or of the wrong type
    #[response(
        status = 400,
        description = "A path or query value missing or of the wrong type"
    )]
    BadRequest(ErrorBody),
    /// content.db could not be read
    #[response(status = 500, description = "content.db could not be read")]
    Content(ErrorBody),
    /// content.db is not open yet
    #[response(
        status = 503,
        description = "content.db is not open yet (`GET /v1/status`)"
    )]
    NoContent(ErrorBody),
}

/// A write's JSON body: not `Content-Type: application/json` is a 415, a body that is not the JSON
/// asked for a 400.
pub(crate) fn body<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    match body {
        Ok(Json(t)) => Ok(t),
        Err(JsonRejection::MissingJsonContentType(_)) => Err(ApiError::UnsupportedMediaType),
        Err(e) => Err(ApiError::BadRequest(e.body_text())),
    }
}

/// The path's parameters; a value of the wrong type is a 400.
pub struct P<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned + Send> FromRequestParts<S> for P<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        match Path::<T>::from_request_parts(parts, state).await {
            Ok(Path(t)) => Ok(P(t)),
            Err(e) => Err(ApiError::BadRequest(e.body_text())),
        }
    }
}

/// The query's parameters; a missing or malformed one is a 400.
pub struct Q<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned + Send> FromRequestParts<S> for Q<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        match Query::<T>::from_request_parts(parts, state).await {
            Ok(Query(t)) => Ok(Q(t)),
            Err(e) => Err(ApiError::BadRequest(e.body_text())),
        }
    }
}

/// The answer, or a 404 naming what is missing.
pub(crate) fn found<T>(v: Option<T>, what: impl FnOnce() -> String) -> Result<T, ApiError> {
    v.ok_or_else(|| ApiError::NotFound(what()))
}

/// Ids separated by commas (`1,2,3`); empty items are skipped, so an empty list is ``.
pub(crate) fn id_list(name: &str, s: &str) -> Result<Vec<i64>, ApiError> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(|x| {
            x.parse()
                .map_err(|_| ApiError::BadRequest(format!("{name}: not an id: {x}")))
        })
        .collect()
}

/// Ids in the query: `?ids=1,2,3`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Ids {
    /// ids separated by commas
    pub ids: String,
}

/// The five XML entities headings are stored with, decoded once, left to right (`&amp;quot;` is `&quot;`).
#[must_use]
pub fn unescape(s: &str) -> Cow<'_, str> {
    const ENTITIES: [(&str, char); 5] = [
        ("&quot;", '"'),
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&apos;", '\''),
    ];
    if !s.contains('&') {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        match ENTITIES.iter().find(|(e, _)| rest.starts_with(e)) {
            Some((e, c)) => {
                out.push(*c);
                rest = &rest[e.len()..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// A heading as plain text.
pub(crate) fn plain(s: &mut Option<String>) {
    if let Some(t) = s
        && let Cow::Owned(o) = unescape(t)
    {
        *t = o;
    }
}

macro_rules! path_params {
    ($($(#[$doc:meta])* $name:ident { $($(#[$fdoc:meta])* $field:ident),+ })+) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
        #[into_params(parameter_in = Path)]
        pub struct $name { $($(#[$fdoc])* pub $field: i64),+ }
    )+};
}

path_params! {
    /// A record by its id.
    Id { /// the id
        id }
    /// A node of a book.
    BookNode { /// the book's id
        book, /// the node's id (0: the book's roots)
        node }
    /// A printed page of a book.
    BookPage { /// the book's id
        book, /// the printed page
        page }
    /// A book.
    Book { /// the book's id
        book }
    /// A category of books.
    Root { /// the category's id
        root }
    /// An item of a lexicon.
    LexiconItem { /// the lexicon (1 غريب, 2 أعلام, 3 بلدان)
        lexicon, /// the word's link: `ربط` of its tag in a text, `link_id` of its item in the tree (not the item's id)
        item }
    /// A verse of the Quran.
    Ayah { /// the verse's id
        ayah }
    /// A scholar.
    Scholar { /// the scholar's id
        scholar }
    /// A topic of the terminology (a node of its tree).
    Topic { /// the topic's node id
        topic }
    /// A term of criticism.
    Term { /// the term's id
        term }
    /// A takhreej group.
    Group { /// the group's id
        group }
    /// A master matn of the comparisons.
    Master { /// the master's id
        master }
    /// A book of a narrator.
    NarratorInBook { /// the narrator's id
        id, /// the book's id
        book }
    /// A form of a narrator's name.
    NarratorForm { /// the narrator's id
        id, /// the form's id (`form_text_id` of `/v1/narrators/{id}/name-forms/summed`)
        form }
    /// A teacher of a narrator.
    StudentOf { /// the student's id
        id, /// the teacher's id
        teacher }
    /// Two narrators.
    NarratorPair { /// the narrator's id
        id, /// the other narrator's id
        other }
    /// A type of relation between narrators.
    RelationType { /// the type's id
        relation_type }
    /// An index.
    Index { /// the index's id
        index }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_five_entities_are_decoded_once_left_to_right() {
        assert_eq!(
            unescape("باب &quot;ما&quot; &lt;x&gt; &apos;y&apos; a&amp;b"),
            "باب \"ما\" <x> 'y' a&b"
        );
        assert_eq!(unescape("&amp;quot;"), "&quot;");
        assert_eq!(unescape("& &nbsp; &"), "& &nbsp; &");
        assert!(matches!(unescape("بلا"), Cow::Borrowed(_)));
    }

    #[test]
    fn an_id_list_skips_empty_items_and_refuses_what_is_not_an_id() {
        assert_eq!(id_list("ids", "1,,2,").unwrap(), [1, 2]);
        assert_eq!(id_list("ids", "").unwrap(), Vec::<i64>::new());
        assert!(matches!(id_list("ids", "1,x"), Err(ApiError::BadRequest(m)) if m.contains("x")));
    }
}
