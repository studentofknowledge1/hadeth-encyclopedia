//! Trees, indexes, lists and the catalog's views: a tree's children, the kinds and items of the indexes, a subject's
//! texts, the proverbs, the nodes carrying an attribute, a view's rows; and the service texts of a lexicon item or a
//! verse.

use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize, Serializer};
use talib_core::catalog::{self, Source};
use talib_core::services::{self, ServiceText};
use talib_core::tree_search::Hits as TreeHits;
use talib_core::trees::{self, Item, Tree};
use talib_core::{lists, markup_index};
use utoipa::openapi::RefOr;
use utoipa::openapi::schema::{ObjectBuilder, OneOfBuilder, Schema, Type};
use utoipa::{IntoParams, PartialSchema, ToSchema};

use crate::error::ApiError;
use crate::routes::{Ayah, Id, Index, LexiconItem, P, Q, ReadErrors, found, id_list};
use crate::state::AppState;

/// A tree of the content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
pub enum TreeName {
    #[serde(rename = "subject")]
    Subject,
    #[serde(rename = "asaned")]
    Asaned,
    #[serde(rename = "controversy")]
    Controversy,
    #[serde(rename = "expressions")]
    Expressions,
    #[serde(rename = "index")]
    Index,
    #[serde(rename = "relation-types")]
    RelationTypes,
    #[serde(rename = "lexicon-1")]
    Lexicon1,
    #[serde(rename = "lexicon-2")]
    Lexicon2,
    #[serde(rename = "lexicon-3")]
    Lexicon3,
}

impl From<TreeName> for Tree {
    fn from(t: TreeName) -> Self {
        match t {
            TreeName::Subject => Tree::Subject,
            TreeName::Asaned => Tree::Asaned,
            TreeName::Controversy => Tree::Controversy,
            TreeName::Expressions => Tree::Expressions,
            TreeName::Index => Tree::Index,
            TreeName::RelationTypes => Tree::RelationTypes,
            TreeName::Lexicon1 => Tree::Lexicon(1),
            TreeName::Lexicon2 => Tree::Lexicon(2),
            TreeName::Lexicon3 => Tree::Lexicon(3),
        }
    }
}

/// A tree.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct TreePath {
    #[param(inline)]
    pub tree: TreeName,
}

/// The parent whose children are asked.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ParentParam {
    /// the parent's id; 0 or left out: the roots
    #[serde(default)]
    pub parent: i64,
}

/// An entry of an index.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct IndexItem {
    pub id: i64,
    pub title: Option<String>,
}

/// A kind of index (verses, notable people, poetry).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct IndexKind {
    pub id: i64,
    pub title: Option<String>,
    pub parent_id: Option<i64>,
    /// the tag whose `ربط` is the item
    pub tag: Option<String>,
}

/// A proverb.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Proverb {
    pub id: i64,
    pub text: Option<String>,
    /// the text it stands in, where its words are linked by its id (`<متن ربط="id">`)
    pub node_id: Option<i64>,
}

/// A cell of a catalog view: null, an integer, a boolean or a text, as the view's column holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell(pub catalog::Value);

impl Serialize for Cell {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match &self.0 {
            catalog::Value::Null => s.serialize_none(),
            catalog::Value::Int(n) => s.serialize_i64(*n),
            catalog::Value::Bool(b) => s.serialize_bool(*b),
            catalog::Value::Text(t) => s.serialize_str(t),
        }
    }
}

impl PartialSchema for Cell {
    fn schema() -> RefOr<Schema> {
        OneOfBuilder::new()
            .item(ObjectBuilder::new().schema_type(Type::Null))
            .item(ObjectBuilder::new().schema_type(Type::Integer).format(Some(
                utoipa::openapi::SchemaFormat::KnownFormat(utoipa::openapi::KnownFormat::Int64),
            )))
            .item(ObjectBuilder::new().schema_type(Type::Boolean))
            .item(ObjectBuilder::new().schema_type(Type::String))
            .description(Some(
                "null, an integer, a boolean or a text, as the view's column holds",
            ))
            .into()
    }
}

impl ToSchema for Cell {}

/// A catalog view's rows: the first `limit`, and how many it has.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ViewRows {
    /// how many rows the view has
    pub total: usize,
    /// its rows, each a list of cells in the view's column order (they differ from view to view)
    pub rows: Vec<Vec<Cell>>,
}

/// The children of a node of a tree, in order.
#[utoipa::path(get, path = "/v1/trees/{tree}/children", operation_id = "get_tree_children", tag = "catalog",
    params(TreePath, ParentParam), responses((status = 200, description = "In order", body = [Item]), ReadErrors))]
pub async fn tree_children(
    State(s): State<AppState>,
    P(t): P<TreePath>,
    Q(q): Q<ParentParam>,
) -> Result<Json<Vec<Item>>, ApiError> {
    let tree = Tree::from(t.tree);
    Ok(Json(
        s.with_content(move |c| Ok(trees::children(c, tree, q.parent)?))
            .await?,
    ))
}

/// The most items one page of a tree's search holds.
pub const MAX_FOUND: usize = 1000;

fn found_limit() -> usize {
    50
}

/// What is looked for in a tree, and the page wanted.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TreeSearchParams {
    /// what is typed: each of its words in the label, harakat, hamza, ة and ى aside (a blank finds nothing); what no
    /// label holds is looked for without the article, a letter joined before it or the hamza at its end (`found_as`)
    pub q: String,
    /// only the items that are that word itself, as for a word met in a text: the first page of them (default false)
    #[serde(default)]
    pub word: bool,
    /// the first item of the page, from 0 (default 0)
    #[serde(default)]
    pub offset: usize,
    /// the most items in the page, 1 to 1000 (default 50)
    #[serde(default = "found_limit")]
    pub limit: usize,
}

/// The items of a tree, at every level of it, whose label holds what is typed, each with the items above it: the
/// closest to what was typed first, of those equally close the higher in the tree first.
#[utoipa::path(get, path = "/v1/trees/{tree}/search", operation_id = "search_tree", tag = "catalog",
    params(TreePath, TreeSearchParams), responses((status = 200, description = "The total and the page", body = TreeHits), ReadErrors))]
pub async fn tree_search(
    State(s): State<AppState>,
    P(t): P<TreePath>,
    Q(q): Q<TreeSearchParams>,
) -> Result<Json<TreeHits>, ApiError> {
    if !(1..=MAX_FOUND).contains(&q.limit) {
        return Err(ApiError::BadRequest(format!(
            "limit {} is not in 1-{MAX_FOUND}",
            q.limit
        )));
    }
    Ok(Json(s.tree_search(Tree::from(t.tree), q).await?))
}

/// The kinds of index.
#[utoipa::path(get, path = "/v1/index-kinds", operation_id = "get_index_kinds", tag = "catalog",
    responses((status = 200, description = "In the tree's order", body = [IndexKind]), ReadErrors))]
pub async fn index_kinds(State(s): State<AppState>) -> Result<Json<Vec<IndexKind>>, ApiError> {
    let rows = s.with_content(|c| Ok(trees::index_kinds(c)?)).await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, title, parent_id, tag)| IndexKind {
                id,
                title,
                parent_id,
                tag,
            })
            .collect(),
    ))
}

/// The entries of an index, by title.
#[utoipa::path(get, path = "/v1/indexes/{index}/items", operation_id = "get_index_items", tag = "catalog",
    params(Index), responses((status = 200, description = "By title", body = [IndexItem]), ReadErrors))]
pub async fn index_items(
    State(s): State<AppState>,
    P(Index { index }): P<Index>,
) -> Result<Json<Vec<IndexItem>>, ApiError> {
    let rows = s
        .with_content(move |c| Ok(trees::index_items(c, index)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, title)| IndexItem { id, title })
            .collect(),
    ))
}

/// A subject of the topic tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Subject {
    pub id: i64,
    pub title: Option<String>,
    /// the subject above it (0 for the tree's root)
    pub parent_id: i64,
}

/// Every subject of the topic tree, each level in id order: a picker finds one among them as the person types, and
/// says where it sits in the tree.
#[utoipa::path(get, path = "/v1/subjects", operation_id = "get_subjects", tag = "catalog",
    responses((status = 200, description = "Each level in id order", body = [Subject]), ReadErrors))]
pub async fn subjects(State(s): State<AppState>) -> Result<Json<Vec<Subject>>, ApiError> {
    let rows = s.with_content(|c| Ok(trees::subjects(c)?)).await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, title, parent_id)| Subject {
                id,
                title,
                parent_id,
            })
            .collect(),
    ))
}

/// How much a subject holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct SubjectCount {
    /// the texts linked to it and to the subjects under it, each once
    pub texts: usize,
}

/// How many texts a subject has with the subjects under it, as many as `GET /v1/subjects/{id}/hits` gives: said on the
/// card of a main topic without its texts being sent (199,281 for the largest).
#[utoipa::path(get, path = "/v1/subjects/{id}/count", operation_id = "get_subject_count", tag = "catalog",
    params(Id), responses((status = 200, description = "0 for no such subject", body = SubjectCount), ReadErrors))]
pub async fn subject_count(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<SubjectCount>, ApiError> {
    let texts = s
        .with_content(move |c| Ok(trees::subject_hit_count(c, id)?))
        .await?;
    Ok(Json(SubjectCount { texts }))
}

/// Which texts of a subject.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SubjectHitsParams {
    /// the subject alone, without the subjects under it (default false: with them)
    #[serde(default)]
    pub only: bool,
    /// only the texts of these books, ids separated by commas (default, or empty: all books)
    #[serde(default)]
    pub books: Option<String>,
}

/// The texts linked to a subject and to the subjects under it (or to it alone), in all books or in some, ascending.
#[utoipa::path(get, path = "/v1/subjects/{id}/hits", operation_id = "get_subject_hits", tag = "catalog",
    params(Id, SubjectHitsParams),
    responses((status = 200, description = "Node ids, ascending", body = [i64]), ReadErrors))]
pub async fn subject_hits(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
    Q(q): Q<SubjectHitsParams>,
) -> Result<Json<Vec<i64>>, ApiError> {
    let books = id_list("books", q.books.as_deref().unwrap_or(""))?;
    Ok(Json(
        s.with_content(move |c| {
            let ids = if q.only {
                trees::subject_own_hits(c, id)?
            } else {
                trees::subject_hits(c, id)?
            };
            if books.is_empty() {
                return Ok(ids);
            }
            Ok(markup_index::nodes_in_books(c, &ids, &books)?)
        })
        .await?,
    ))
}

/// The proverbs, in id order.
#[utoipa::path(get, path = "/v1/proverbs", operation_id = "get_proverbs", tag = "catalog",
    responses((status = 200, description = "In id order", body = [Proverb]), ReadErrors))]
pub async fn proverbs(State(s): State<AppState>) -> Result<Json<Vec<Proverb>>, ApiError> {
    let (rows, nodes) = s
        .with_content(|c| Ok((lists::proverbs(c)?, lists::proverb_nodes(c)?)))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, text)| Proverb {
                id,
                text,
                node_id: nodes.get(&id).copied(),
            })
            .collect(),
    ))
}

/// The texts an attribute is searched in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum AttributeSource {
    /// the hadith books
    Hadith,
    /// the service books
    Services,
}

/// An attribute of the markup.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AttributeParams {
    #[param(inline)]
    pub source: AttributeSource,
    /// the element's tag
    pub tag: String,
    /// its `ربط` attribute, compared whole
    pub value: String,
}

/// The nodes carrying an element `<tag ربط="value">`, the attribute exactly `value`, ascending.
#[utoipa::path(get, path = "/v1/attribute-nodes", operation_id = "get_attribute_nodes", tag = "catalog",
    params(AttributeParams), responses((status = 200, description = "Node ids, ascending", body = [i64]), ReadErrors))]
pub async fn attribute_nodes(
    State(s): State<AppState>,
    Q(q): Q<AttributeParams>,
) -> Result<Json<Vec<i64>>, ApiError> {
    let source = match q.source {
        AttributeSource::Hadith => Source::Hadith,
        AttributeSource::Services => Source::Services,
    };
    Ok(Json(
        s.with_content(move |c| Ok(catalog::attribute_nodes(c, source, &q.tag, &q.value)?))
            .await?,
    ))
}

/// A catalog view.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct ViewPath {
    /// the view's name (`AmthalList`…)
    pub name: String,
}

/// What a view is asked for.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ViewParams {
    /// its first parameter
    #[serde(default)]
    pub p1: Option<i64>,
    /// the comparison table of the dynamic views
    #[serde(default)]
    pub table: Option<i64>,
    /// how many rows are wanted (the big views are only counted past it); all when left out
    #[serde(default)]
    pub limit: Option<usize>,
}

/// The rows of a catalog view, at most `limit`, and how many it has.
#[utoipa::path(get, path = "/v1/views/{name}", operation_id = "get_view", tag = "catalog", params(ViewPath, ViewParams),
    responses((status = 200, description = "Its rows", body = ViewRows), (status = 404, description = "No view of this name", body = crate::error::ErrorBody), ReadErrors))]
pub async fn view(
    State(s): State<AppState>,
    P(v): P<ViewPath>,
    Q(q): Q<ViewParams>,
) -> Result<Json<ViewRows>, ApiError> {
    let args = catalog::Args {
        p1: q.p1,
        table: q.table,
        limit: q.limit,
    };
    let name = v.name;
    let out = s
        .with_content(move |c| {
            let out = catalog::view(c, &name, &args).transpose()?;
            found(out, || format!("no catalog view named {name}"))
        })
        .await?;
    Ok(Json(ViewRows {
        total: out.total,
        rows: out
            .rows
            .into_iter()
            .map(|r| r.into_iter().map(Cell).collect())
            .collect(),
    }))
}

/// The texts that describe an item of a lexicon, in node order.
#[utoipa::path(get, path = "/v1/lexicons/{lexicon}/items/{item}/texts", operation_id = "get_lexicon_texts",
    tag = "catalog", params(LexiconItem), responses((status = 200, description = "The texts", body = [ServiceText]), ReadErrors))]
pub async fn lexicon_texts(
    State(s): State<AppState>,
    P(LexiconItem { lexicon, item }): P<LexiconItem>,
) -> Result<Json<Vec<ServiceText>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(services::lexicon_texts(c, lexicon, item)?))
            .await?,
    ))
}

/// The tafsir of a verse: the service texts that explain it, in node order.
#[utoipa::path(get, path = "/v1/ayahs/{ayah}/tafsir", operation_id = "get_ayah_tafsir", tag = "catalog",
    params(Ayah), responses((status = 200, description = "The texts", body = [ServiceText]), ReadErrors))]
pub async fn tafsir(
    State(s): State<AppState>,
    P(Ayah { ayah }): P<Ayah>,
) -> Result<Json<Vec<ServiceText>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(services::ayah_texts(c, ayah, false)?))
            .await?,
    ))
}

/// The readings of a verse: the service texts about them, in node order.
#[utoipa::path(get, path = "/v1/ayahs/{ayah}/readings", operation_id = "get_ayah_readings", tag = "catalog",
    params(Ayah), responses((status = 200, description = "The texts", body = [ServiceText]), ReadErrors))]
pub async fn readings(
    State(s): State<AppState>,
    P(Ayah { ayah }): P<Ayah>,
) -> Result<Json<Vec<ServiceText>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(services::ayah_texts(c, ayah, true)?))
            .await?,
    ))
}
