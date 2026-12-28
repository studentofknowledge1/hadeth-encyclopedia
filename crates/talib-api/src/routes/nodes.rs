//! The texts (nodes) of the books: one node, its ancestors and subjects, many by id (cards and texts), the
//! children and headings under a node of a book, the texts on a printed page. Headings come as plain text.

use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize};
use talib_core::nodes::{self, Heading, Node, NodeCard, NodeChapter, NodeText};
use talib_core::services::{self, NodeSubject};
use utoipa::{IntoParams, ToSchema};

use crate::error::ApiError;
use crate::routes::{
    BookNode, BookPage, Id, Ids, LookupErrors, P, Q, ReadErrors, found, id_list, plain,
};
use crate::state::AppState;

/// A child of a node in a book.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ChildNode {
    /// the child's node id
    pub id: i64,
    /// the first paragraph at or after it in the book
    pub paragraph: Option<i64>,
}

/// One node: its text, book, place, hadith fields and neighbouring paragraphs; `tarf` and `chapter_text` as plain
/// text.
#[utoipa::path(get, path = "/v1/nodes/{id}", operation_id = "get_node", tag = "nodes", params(Id),
    responses((status = 200, description = "The node", body = Node), LookupErrors))]
pub async fn node(State(s): State<AppState>, P(Id { id }): P<Id>) -> Result<Json<Node>, ApiError> {
    let mut n = found(
        s.with_content(move |c| Ok(nodes::node(c, id)?)).await?,
        || format!("no node {id}"),
    )?;
    plain(&mut n.tarf);
    plain(&mut n.chapter_text);
    Ok(Json(n))
}

/// The node and its ancestors up to the root of its tree, from the root down; headings as plain text.
#[utoipa::path(get, path = "/v1/nodes/{id}/ancestors", operation_id = "get_node_ancestors", tag = "nodes",
    params(Id), responses((status = 200, description = "The root first, the node last", body = [Heading]), ReadErrors))]
pub async fn ancestors(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<Heading>>, ApiError> {
    let mut hs = s
        .with_content(move |c| Ok(nodes::ancestors(c, id)?))
        .await?;
    hs.iter_mut().for_each(|h| plain(&mut h.tarf));
    Ok(Json(hs))
}

/// The subjects (topic tree) a text is linked to, each titled with its ancestors.
#[utoipa::path(get, path = "/v1/nodes/{id}/subjects", operation_id = "get_node_subjects", tag = "nodes",
    params(Id), responses((status = 200, description = "By subject id", body = [NodeSubject]), ReadErrors))]
pub async fn subjects(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<NodeSubject>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(services::subjects_of_node(c, id)?))
            .await?,
    ))
}

/// Texts by id, in the order asked (an unknown id is left out): the card and the content; `tarf` as plain text.
#[utoipa::path(get, path = "/v1/nodes/texts", operation_id = "get_node_texts", tag = "nodes", params(Ids),
    responses((status = 200, description = "The texts", body = [NodeText]), ReadErrors))]
pub async fn texts(
    State(s): State<AppState>,
    Q(q): Q<Ids>,
) -> Result<Json<Vec<NodeText>>, ApiError> {
    let ids = id_list("ids", &q.ids)?;
    let mut ts = s
        .with_content(move |c| Ok(nodes::texts_by_ids(c, &ids)?))
        .await?;
    ts.iter_mut().for_each(|t| plain(&mut t.card.tarf));
    Ok(Json(ts))
}

/// Cards of texts by id, in the order asked (an unknown id is left out): the book, the opening words, the number;
/// `tarf` as plain text.
#[utoipa::path(get, path = "/v1/nodes/cards", operation_id = "get_node_cards", tag = "nodes", params(Ids),
    responses((status = 200, description = "The cards", body = [NodeCard]), ReadErrors))]
pub async fn cards(
    State(s): State<AppState>,
    Q(q): Q<Ids>,
) -> Result<Json<Vec<NodeCard>>, ApiError> {
    let ids = id_list("ids", &q.ids)?;
    let mut cs = s
        .with_content(move |c| Ok(nodes::cards_by_ids(c, &ids)?))
        .await?;
    cs.iter_mut().for_each(|card| plain(&mut card.tarf));
    Ok(Json(cs))
}

/// The section (كتاب) and the chapter (باب) of texts by id, in the order asked (an unknown id is left out), as plain
/// text; null where a text is in none.
#[utoipa::path(get, path = "/v1/nodes/chapters", operation_id = "get_node_chapters", tag = "nodes", params(Ids),
    responses((status = 200, description = "The headings", body = [NodeChapter]), ReadErrors))]
pub async fn chapters(
    State(s): State<AppState>,
    Q(q): Q<Ids>,
) -> Result<Json<Vec<NodeChapter>>, ApiError> {
    let ids = id_list("ids", &q.ids)?;
    let mut cs = s
        .with_content(move |c| Ok(nodes::chapters_by_ids(c, &ids)?))
        .await?;
    for c in &mut cs {
        plain(&mut c.section);
        plain(&mut c.chapter);
    }
    Ok(Json(cs))
}

/// The children of a node inside a book, each with the first paragraph at or after it.
#[utoipa::path(get, path = "/v1/books/{book}/nodes/{node}/children", operation_id = "get_node_children",
    tag = "nodes", params(BookNode),
    responses((status = 200, description = "By node id", body = [ChildNode]), ReadErrors))]
pub async fn children(
    State(s): State<AppState>,
    P(BookNode { book, node }): P<BookNode>,
) -> Result<Json<Vec<ChildNode>>, ApiError> {
    let rows = s
        .with_content(move |c| Ok(nodes::children_in_book(c, node, book)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, paragraph)| ChildNode { id, paragraph })
            .collect(),
    ))
}

/// The children of a node inside a book as headings, in reading order (node 0: the book's roots); headings as plain
/// text.
#[utoipa::path(get, path = "/v1/books/{book}/nodes/{node}/headings", operation_id = "get_node_headings",
    tag = "nodes", params(BookNode),
    responses((status = 200, description = "In reading order", body = [Heading]), ReadErrors))]
pub async fn headings(
    State(s): State<AppState>,
    P(BookNode { book, node }): P<BookNode>,
) -> Result<Json<Vec<Heading>>, ApiError> {
    let mut hs = s
        .with_content(move |c| Ok(nodes::headings_in_book(c, node, book)?))
        .await?;
    hs.iter_mut().for_each(|h| plain(&mut h.tarf));
    Ok(Json(hs))
}

/// The part of a printed page.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PartParam {
    /// the printed part (volume); 0 or left out: any part
    #[serde(default)]
    pub part: i64,
}

/// The texts of a book that stand on a printed page (the first 20, ascending).
#[utoipa::path(get, path = "/v1/books/{book}/pages/{page}/nodes", operation_id = "get_page_nodes", tag = "nodes",
    params(BookPage, PartParam),
    responses((status = 200, description = "Node ids, ascending", body = [i64]), ReadErrors))]
pub async fn on_page(
    State(s): State<AppState>,
    P(BookPage { book, page }): P<BookPage>,
    Q(q): Q<PartParam>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(nodes::nodes_on_page(c, book, q.part, page)?))
            .await?,
    ))
}
