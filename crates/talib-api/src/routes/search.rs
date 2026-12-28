//! `POST /v1/search`: the full-text search, a page of hits at a time; `POST /v1/search/marks`: the words of a text that a
//! search matched. POSTs because their criteria (a list) do not fit a query string; they change nothing.

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use serde::{Deserialize, Serialize};
use talib_core::named_topics::Offer;
use talib_core::search::{Combine, Hit, Mark, Mode, SearchRequest, TierCount};
use utoipa::ToSchema;

use crate::error::{ApiError, ErrorBody};
use crate::routes::{body, plain};
use crate::state::{AppState, Filter, SearchKey, TopicsOf};

/// The most hits one page holds.
pub const MAX_LIMIT: usize = 1000;
/// The hits a page holds when the request names none.
pub const DEFAULT_LIMIT: usize = 20;

fn default_limit() -> usize {
    DEFAULT_LIMIT
}

/// A search: its text and how its words are matched, the books to search, more criteria, and the page wanted. The
/// text may be empty when another criterion is given (a topic or a narrator alone is a search).
#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchQuery {
    pub mode: Mode,
    /// as one of `extra`, `nearest` means all the words
    pub combine: Combine,
    /// also the words spelled with a common misspelling (default false)
    #[serde(default)]
    pub misspell: bool,
    pub text: String,
    /// only these books (default: all the hadith books, the books of the index); a service book named here is
    /// searched in its own texts, read when it is first searched (about half a second for the largest)
    #[serde(default)]
    pub book_ids: Option<Vec<i64>>,
    /// more criteria: a hit satisfies all of them (a multi search; default none)
    #[serde(default)]
    pub extra: Vec<Criterion>,
    /// topics: a hit is linked to each of them (multi search criteria too; default none)
    #[serde(default)]
    pub subjects: Vec<SubjectCriterion>,
    /// narrators: a hit has each of them in one of its chains (`GET /v1/narrators/{id}/hadiths`'s; default none)
    #[serde(default)]
    pub narrators: Vec<i64>,
    /// words no hit has (default none): the hits with those of any of them are left out, matched in the mode it is given
    /// (a phrase with `phrase`). They narrow a search and are none by themselves. With `misspell` only what was typed is
    /// forgiven (the hamza of an alef typed bare; ه for ة and ي for ى where the texts hardly have the word as typed), so
    /// that no other word is left out unseen
    #[serde(default)]
    pub exclude: Vec<Criterion>,
    /// also the topics the words of `text` name (default false), for a list that offers them
    #[serde(default)]
    pub topics: bool,
    /// the first hit of the page, from 0 (default 0)
    #[serde(default)]
    pub offset: usize,
    /// the most hits in the page, 1 to 1000 (default 20)
    #[serde(default = "default_limit")]
    pub limit: usize,
}

/// One more criterion of a multi search, on the same books.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub mode: Mode,
    pub combine: Combine,
    #[serde(default)]
    pub misspell: bool,
    pub text: String,
}

impl Criterion {
    /// The search of its words in the books searched.
    fn request(self, book_ids: Option<Vec<i64>>) -> SearchRequest {
        SearchRequest {
            mode: self.mode,
            combine: self.combine,
            misspell: self.misspell,
            text: self.text,
            book_ids,
        }
    }
}

/// A topic of the topic tree as a criterion of a multi search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SubjectCriterion {
    /// the topic (`GET /v1/subjects`)
    pub id: i64,
    /// the topic alone, without the topics under it (default false: with them)
    #[serde(default)]
    pub only: bool,
}

/// A page of hits.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct SearchPage {
    /// how many hits the search has in all
    pub total: usize,
    /// how many books were searched (`book_ids` null: all the hadith books)
    pub books: usize,
    /// for `nearest` only: how many hits each tier has, in the order the hits come (the texts with the phrase, then
    /// with all the words, then with some); the pages go through them one after another. A search of one word has the
    /// first tier alone, the others 0
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiers: Option<Vec<TierCount>>,
    /// the texts asked (`text`, one of `extra`, one of `exclude`) whose words are in no text with the vowel signs they were
    /// typed with (for `nearest`: not as a phrase), in the mode `exact`: they were searched without their signs. Not
    /// said when there are none
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unsigned: Vec<String>,
    /// for `nearest` and `phrase`: the words searched in place of `text`, when it opens with what names nothing («حديث
    /// عن», «معنى», «صحة حديث») and is in no text as a phrase with it. Not said when `text` was searched. The other pages
    /// and the marks may be asked with either; `unsigned` names these words
    #[serde(skip_serializing_if = "Option::is_none")]
    pub searched: Option<String>,
    /// when `topics` was asked: at most 3 topics of the tree. When `text` is the whole search, those it names («بر
    /// الوالدين»), the one with the most texts first; else, when its words are in no text together, those near them.
    /// Not said when there are none
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub topics: Vec<Offer>,
    /// the page's, in the engine's order (id order; the nearest first for `nearest`); their headings as plain text
    pub hits: Vec<Hit>,
}

/// Searches the texts: the total, and a page of hits. The ids found are kept for the next pages: the same search
/// with another `offset` does not search again.
#[utoipa::path(post, path = "/v1/search", operation_id = "search", tag = "search", request_body = SearchQuery,
    responses(
        (status = 200, description = "The total and the page", body = SearchPage),
        (status = 400, description = "Not a search (no words, topic or narrator, a criterion without words), or a limit not in 1-1000", body = ErrorBody),
        (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
        (status = 500, description = "The search failed", body = ErrorBody),
        (status = 503, description = "The search index is not open yet", body = ErrorBody),
    ))]
pub async fn post(
    State(state): State<AppState>,
    req: Result<Json<SearchQuery>, JsonRejection>,
) -> Result<Json<SearchPage>, ApiError> {
    let q = body(req)?;
    if !(1..=MAX_LIMIT).contains(&q.limit) {
        return Err(ApiError::BadRequest(format!(
            "limit {} is not in 1-{MAX_LIMIT}",
            q.limit
        )));
    }
    let mut words = q.extra.iter().chain(&q.exclude);
    if words.any(|c| c.text.trim().is_empty()) {
        return Err(ApiError::BadRequest("a criterion has no words".into()));
    }
    if q.text.trim().is_empty()
        && q.extra.is_empty()
        && q.subjects.is_empty()
        && q.narrators.is_empty()
    {
        return Err(ApiError::BadRequest(
            "a search needs words, a topic or a narrator (words to leave out are none)".into(),
        ));
    }
    let several = q.text.split_whitespace().nth(1).is_some();
    let topics = (q.topics && !q.text.trim().is_empty()).then_some(TopicsOf {
        named: q.extra.is_empty()
            && q.exclude.is_empty()
            && q.subjects.is_empty()
            && q.narrators.is_empty(),
        near: several && q.combine == Combine::Nearest,
    });
    let main = Criterion {
        mode: q.mode,
        combine: q.combine,
        misspell: q.misspell,
        text: q.text,
    };
    let requests = |of: Vec<Criterion>| -> Vec<SearchRequest> {
        of.into_iter()
            .map(|c| c.request(q.book_ids.clone()))
            .collect()
    };
    let key = SearchKey {
        main: main.request(q.book_ids.clone()),
        extra: requests(q.extra),
        exclude: requests(q.exclude),
        filters: q
            .subjects
            .iter()
            .map(|s| Filter::Subject {
                id: s.id,
                only: s.only,
            })
            .chain(q.narrators.iter().map(|&n| Filter::Narrator(n)))
            .collect(),
    };
    let mut found = state.search(key, q.offset, q.limit, topics).await?;
    found.hits.iter_mut().for_each(|h| plain(&mut h.heading));
    Ok(Json(SearchPage {
        total: found.total,
        books: found.books,
        tiers: (!found.tiers.is_empty()).then_some(found.tiers),
        unsigned: found.unsigned,
        searched: found.searched,
        topics: found.topics,
        hits: found.hits,
    }))
}

/// The words of a search to look for in some texts: what `POST /v1/search` was asked, without its page, its topics and
/// its narrators, which are no words.
#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MarksQuery {
    pub mode: Mode,
    pub combine: Combine,
    #[serde(default)]
    pub misspell: bool,
    /// may be empty when `extra` has words
    pub text: String,
    /// the books that were searched (default: all the hadith books)
    #[serde(default)]
    pub book_ids: Option<Vec<i64>>,
    /// the search's other criteria of words
    #[serde(default)]
    pub extra: Vec<Criterion>,
    /// the texts, 1 to 1000
    pub nodes: Vec<i64>,
}

/// The words of a text that a search matched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct NodeMarks {
    pub node_id: i64,
    /// in the order of the text; none when it has none of the words asked
    pub marks: Vec<Mark>,
}

/// The words of some texts that a search matched, in the mode it was made in, by their places in the text: what the
/// result list, the reader and the card mark. Where the words asked stand one after another (`phrase`, `nearest`) they
/// are marked there alone. The texts need not be hits; one that is not there is left out.
#[utoipa::path(post, path = "/v1/search/marks", operation_id = "search_marks", tag = "search", request_body = MarksQuery,
    responses(
        (status = 200, description = "The texts with their words matched, in the order asked", body = [NodeMarks]),
        (status = 400, description = "No words, a criterion without words, or a number of texts not in 1-1000", body = ErrorBody),
        (status = 415, description = "Not Content-Type: application/json", body = ErrorBody),
        (status = 500, description = "The texts or the index cannot be read", body = ErrorBody),
        (status = 503, description = "The search index is not open yet", body = ErrorBody),
    ))]
pub async fn marks(
    State(state): State<AppState>,
    req: Result<Json<MarksQuery>, JsonRejection>,
) -> Result<Json<Vec<NodeMarks>>, ApiError> {
    let q = body(req)?;
    if !(1..=MAX_LIMIT).contains(&q.nodes.len()) {
        return Err(ApiError::BadRequest(format!(
            "{} texts, not 1-{MAX_LIMIT}",
            q.nodes.len()
        )));
    }
    if q.extra.iter().any(|c| c.text.trim().is_empty()) {
        return Err(ApiError::BadRequest("a criterion has no words".into()));
    }
    let main = (!q.text.trim().is_empty()).then_some(Criterion {
        mode: q.mode,
        combine: q.combine,
        misspell: q.misspell,
        text: q.text,
    });
    let criteria: Vec<SearchRequest> = main
        .into_iter()
        .chain(q.extra)
        .map(|c| c.request(q.book_ids.clone()))
        .collect();
    if criteria.is_empty() {
        return Err(ApiError::BadRequest("no words to look for".into()));
    }
    let found = state.marks(criteria, q.nodes).await?;
    Ok(Json(
        found
            .into_iter()
            .map(|(node_id, marks)| NodeMarks { node_id, marks })
            .collect(),
    ))
}
