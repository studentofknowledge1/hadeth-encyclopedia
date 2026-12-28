//! A hadith's services, service texts, chains (isnads and their tree), judgments, takhreej and compound matns; the
//! hadith found by chain or by number; an isnad, a takhreej group, a compound matn and the matn comparisons by id.

use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize};
use talib_core::counterparts::{self, Counterparts};
use talib_core::criticism::SayRef;
use talib_core::isnad::{self, Chain, ChainTree, Isnad, TreeScope};
use talib_core::matn_comparison::{self, Comparison};
use talib_core::services::{self, HadithService, ServiceText};
use talib_core::soundness::{self, Soundness};
use talib_core::takhreej::{Narration, Witness};
use talib_core::{judgments, lists, markup_index, takhreej};
use utoipa::{IntoParams, ToSchema};

use crate::error::ApiError;
use crate::routes::{Group, Id, Ids, LookupErrors, Master, P, Q, ReadErrors, found, id_list};
use crate::state::AppState;

/// A compound matn.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct CompoundMatn {
    /// decoded; null when it has none
    pub text: Option<String>,
}

/// The services a hadith has (its flags), with their names.
#[utoipa::path(get, path = "/v1/hadith/{id}/services", operation_id = "get_hadith_services", tag = "hadith",
    params(Id), responses((status = 200, description = "By bit; none for an unknown hadith", body = [HadithService]), ReadErrors))]
pub async fn services(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<HadithService>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(services::hadith_services(c, id)?))
            .await?,
    ))
}

/// The service types asked.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TypesParam {
    /// service type ids, separated by commas
    pub types: String,
}

/// The service-book texts a hadith has under some service types, in the services' order.
#[utoipa::path(get, path = "/v1/hadith/{id}/service-texts", operation_id = "get_service_texts", tag = "hadith",
    params(Id, TypesParam), responses((status = 200, description = "The texts", body = [ServiceText]), ReadErrors))]
pub async fn service_texts(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
    Q(q): Q<TypesParam>,
) -> Result<Json<Vec<ServiceText>>, ApiError> {
    let types = id_list("types", &q.types)?;
    Ok(Json(
        s.with_content(move |c| Ok(services::service_texts(c, id, &types)?))
            .await?,
    ))
}

/// The commentaries of a hadith («الشرح»): its own, then those of the other hadiths of its takhreej groups, each text
/// once, a book's together. Their references are read with `/v1/nodes/cards`, a text with `/v1/nodes/texts`.
#[utoipa::path(get, path = "/v1/hadith/{id}/commentaries", operation_id = "get_hadith_commentaries", tag = "hadith",
    params(Id), responses((status = 200, description = "Node ids, by book, the books of its own first", body = [i64]), ReadErrors))]
pub async fn commentaries(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(services::commentaries(c, id)?))
            .await?,
    ))
}

/// The chains (isnads) of a hadith.
#[utoipa::path(get, path = "/v1/hadith/{id}/isnads", operation_id = "get_hadith_isnads", tag = "hadith", params(Id),
    responses((status = 200, description = "The chains", body = [Chain]), ReadErrors))]
pub async fn isnads(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<Chain>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(isnad::isnads_of_hadith(c, id)?))
            .await?,
    ))
}

/// Which chains a tree draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    /// the hadith's own chains
    Hadith,
    /// the chains of every hadith of its takhreej
    Takhreej,
}

/// The chains a tree draws.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ScopeParam {
    #[param(inline)]
    pub scope: Scope,
}

/// The tree of a hadith's chains (or of its takhreej's), its narrators with their grades, and where the chains end.
#[utoipa::path(get, path = "/v1/hadith/{id}/chain-tree", operation_id = "get_chain_tree", tag = "hadith",
    params(Id, ScopeParam), responses((status = 200, description = "The tree", body = ChainTree), ReadErrors))]
pub async fn chain_tree(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
    Q(q): Q<ScopeParam>,
) -> Result<Json<ChainTree>, ApiError> {
    let scope = match q.scope {
        Scope::Hadith => TreeScope::Hadith,
        Scope::Takhreej => TreeScope::Takhreej,
    };
    Ok(Json(
        s.with_content(move |c| Ok(isnad::chain_tree(c, id, scope)?))
            .await?,
    ))
}

/// The judgments on a hadith.
#[utoipa::path(get, path = "/v1/hadith/{id}/judgments", operation_id = "get_hadith_judgments", tag = "hadith",
    params(Id), responses((status = 200, description = "Judgment ids", body = [i64]), ReadErrors))]
pub async fn judgments(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(judgments::judgment_ids_of_hadith(c, id)?))
            .await?,
    ))
}

/// The judgments on a hadith by scholar, each with where it is said (book, part and page, the hadith's number, the
/// passage to mark): a scholar's same words said in several places once, with every reference.
#[utoipa::path(get, path = "/v1/hadith/{id}/judgments/by-scholar", operation_id = "get_hadith_judgments_by_scholar",
    tag = "hadith", params(Id),
    responses((status = 200, description = "By scholar; none for an unknown hadith", body = [judgments::JudgmentGroup]), ReadErrors))]
pub async fn judgments_by_scholar(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<judgments::JudgmentGroup>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(judgments::judgments_by_scholar(c, id)?))
            .await?,
    ))
}

/// The most hadiths one request asks of: a page of results has 20.
const MOST_SOUNDNESS: usize = 100;

/// What our books say of the soundness of some hadiths, for the one line under each: whether it is in صحيح البخاري or
/// صحيح مسلم, where its origin is there, the scholars' rulings in their own words with their sources (those that
/// differ together), and how many more judgments there are. It is what they say, never a verdict of the program.
#[utoipa::path(get, path = "/v1/hadith/soundness", operation_id = "get_hadith_soundness", tag = "hadith",
    params(Ids), responses((status = 200, description = "In the order asked; at most 100 ids. A heading, a service \
        book's text and an unknown id are left out", body = [Soundness]), ReadErrors))]
pub async fn soundness(
    State(s): State<AppState>,
    Q(q): Q<Ids>,
) -> Result<Json<Vec<Soundness>>, ApiError> {
    let ids = id_list("ids", &q.ids)?;
    if ids.len() > MOST_SOUNDNESS {
        return Err(ApiError::BadRequest(format!(
            "ids: {} are more than {MOST_SOUNDNESS}",
            ids.len()
        )));
    }
    Ok(Json(
        s.with_content(move |c| Ok(soundness::soundness(c, &ids)?))
            .await?,
    ))
}

/// The takhreej groups a hadith is in.
#[utoipa::path(get, path = "/v1/hadith/{id}/takhreej-groups", operation_id = "get_takhreej_groups", tag = "hadith",
    params(Id), responses((status = 200, description = "Group ids", body = [i64]), ReadErrors))]
pub async fn takhreej_groups(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(takhreej::groups_of(c, id)?))
            .await?,
    ))
}

/// Where the takhreej and ilal books speak of a hadith («في كتب التخريج والعلل»): the book, part and page of each
/// passage and the passage to mark, by the death of the book's author.
#[utoipa::path(get, path = "/v1/hadith/{id}/takhreej-books", operation_id = "get_takhreej_books", tag = "hadith",
    params(Id), responses((status = 200, description = "One per node; none for an unknown hadith", body = [SayRef]), ReadErrors))]
pub async fn takhreej_books(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<SayRef>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(takhreej::takhreej_books(c, id)?))
            .await?,
    ))
}

/// The takhreej of a hadith whole: it and every narration of it in the books, each with all it is cited by (the book, its
/// author, the number, the part and page) and the groups it shares with the hadith. Their texts are read with
/// `/v1/nodes/texts`, their chains with `/v1/hadith/{id}/chain-tree`.
#[utoipa::path(get, path = "/v1/hadith/{id}/takhreej", operation_id = "get_takhreej", tag = "hadith",
    params(Id), responses((status = 200, description = "By the books' order in the app's lists (the six books first), \
        then as the book has them; the hadith alone when it is in no group, none for an unknown one",
        body = [Narration]), ReadErrors))]
pub async fn takhreej(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<Narration>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(takhreej::narrations(c, id)?))
            .await?,
    ))
}

/// The hadith that share a takhreej group with a hadith.
#[utoipa::path(get, path = "/v1/hadith/{id}/takhreej-sharing", operation_id = "get_takhreej_sharing",
    tag = "hadith", params(Id), responses((status = 200, description = "Hadith ids", body = [i64]), ReadErrors))]
pub async fn takhreej_sharing(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(takhreej::hadiths_sharing_a_group(c, id)?))
            .await?,
    ))
}

/// The additions (زوائد) of a hadith.
#[utoipa::path(get, path = "/v1/hadith/{id}/additions", operation_id = "get_hadith_additions", tag = "hadith",
    params(Id), responses((status = 200, description = "Hadith ids", body = [i64]), ReadErrors))]
pub async fn additions(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(takhreej::additions(c, id)?))
            .await?,
    ))
}

/// The witnesses (شواهد) of a hadith by the man each is from: its additions under the first narrator of their chains; an
/// addition without a chain is left out. Their references are read with `/v1/nodes/cards`.
#[utoipa::path(get, path = "/v1/hadith/{id}/witnesses", operation_id = "get_hadith_witnesses", tag = "hadith",
    params(Id), responses((status = 200, description = "In the order the men are met", body = [Witness]), ReadErrors))]
pub async fn witnesses(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<Witness>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(takhreej::witnesses(c, id)?))
            .await?,
    ))
}

/// Hadiths and the books to find them in.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CounterpartsParams {
    /// the hadiths' ids, separated by commas (a page of a comparison of books)
    pub ids: String,
    /// the books' ids, separated by commas
    pub books: String,
}

/// The same hadith in other books: each hadith asked (an unknown one is left out) with those of the books that share a
/// takhreej group with it, the nearest text first, and how the data says its text stands to the hadith's («بمثله
/// مختصرا.»). A hadith `/v1/books/{book}/compare` gives as agreed with some books has one at least in each. Their texts
/// are read with `/v1/nodes/texts`.
#[utoipa::path(get, path = "/v1/hadith/counterparts", operation_id = "get_hadith_counterparts", tag = "hadith",
    params(CounterpartsParams),
    responses((status = 200, description = "In the order asked", body = [Counterparts]), ReadErrors))]
pub async fn counterparts(
    State(s): State<AppState>,
    Q(q): Q<CounterpartsParams>,
) -> Result<Json<Vec<Counterparts>>, ApiError> {
    let ids = id_list("ids", &q.ids)?;
    let books = id_list("books", &q.books)?;
    Ok(Json(
        s.with_content(move |c| Ok(counterparts::counterparts(c, &ids, &books)?))
            .await?,
    ))
}

/// The compound matns of a hadith.
#[utoipa::path(get, path = "/v1/hadith/{id}/compound-matns", operation_id = "get_hadith_compound_matns",
    tag = "hadith", params(Id), responses((status = 200, description = "Compound matn ids", body = [i64]), ReadErrors))]
pub async fn compound_matns(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(takhreej::compound_ids_of_hadith(c, id)?))
            .await?,
    ))
}

/// Which of the hadith with a compound matn.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CompoundParams {
    /// only those whose text, with its book's title, has each word typed, harakat, hamza, ة and ى aside (default, or
    /// blank: all)
    #[serde(default)]
    pub q: String,
}

/// The hadith that have a compound matn, ascending.
#[utoipa::path(get, path = "/v1/hadith/compound", operation_id = "get_compound_hadith", tag = "hadith",
    params(CompoundParams), responses((status = 200, description = "Hadith ids, ascending", body = [i64]), ReadErrors))]
pub async fn compound(
    State(s): State<AppState>,
    Q(q): Q<CompoundParams>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(if q.q.trim().is_empty() {
        s.with_content(|c| Ok(lists::compound_hadith(c)?)).await?
    } else {
        s.compound_search(q.q).await?
    }))
}

/// The start of a chain.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct NarratorsParam {
    /// narrator ids, separated by commas, from the first
    pub narrators: String,
}

/// The hadith whose chain starts with these narrators.
#[utoipa::path(get, path = "/v1/hadith/by-chain", operation_id = "get_hadith_by_chain", tag = "hadith",
    params(NarratorsParam), responses((status = 200, description = "Hadith ids", body = [i64]), ReadErrors))]
pub async fn by_chain(
    State(s): State<AppState>,
    Q(q): Q<NarratorsParam>,
) -> Result<Json<Vec<i64>>, ApiError> {
    let narrators = id_list("narrators", &q.narrators)?;
    Ok(Json(
        s.with_content(move |c| Ok(isnad::hadith_of_chain_prefix(c, &narrators)?))
            .await?,
    ))
}

/// A number to find in a book.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct NumberedParams {
    /// the kind of number: 1, 2 or 3
    pub kind: i64,
    /// a word the number contains
    pub token: String,
    /// the book's id
    pub book: i64,
}

/// The hadith of a book whose number of a kind contains a word.
#[utoipa::path(get, path = "/v1/hadith/numbered", operation_id = "get_numbered_hadith", tag = "hadith",
    params(NumberedParams), responses((status = 200, description = "Hadith ids", body = [i64]), ReadErrors))]
pub async fn numbered(
    State(s): State<AppState>,
    Q(q): Q<NumberedParams>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| {
            Ok(markup_index::hadith_numbered_in_book(
                c, q.kind, &q.token, q.book,
            )?)
        })
        .await?,
    ))
}

/// An isnad: its narrators and types.
#[utoipa::path(get, path = "/v1/isnads/{id}", operation_id = "get_isnad", tag = "hadith", params(Id),
    responses((status = 200, description = "The isnad", body = Isnad), LookupErrors))]
pub async fn isnad(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Isnad>, ApiError> {
    Ok(Json(found(
        s.with_content(move |c| Ok(isnad::isnad(c, id)?)).await?,
        || format!("no isnad {id}"),
    )?))
}

/// The hadith of a takhreej group.
#[utoipa::path(get, path = "/v1/takhreej-groups/{group}/hadith", operation_id = "get_takhreej_group",
    tag = "hadith", params(Group), responses((status = 200, description = "Hadith ids", body = [i64]), ReadErrors))]
pub async fn takhreej_group(
    State(s): State<AppState>,
    P(Group { group }): P<Group>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(takhreej::hadiths_in_group(c, group)?))
            .await?,
    ))
}

/// A compound matn.
#[utoipa::path(get, path = "/v1/compound-matns/{id}", operation_id = "get_compound_matn", tag = "hadith",
    params(Id), responses((status = 200, description = "The matn", body = CompoundMatn), LookupErrors))]
pub async fn compound_matn(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<CompoundMatn>, ApiError> {
    let text = found(
        s.with_content(move |c| Ok(takhreej::compound_matn(c, id)?))
            .await?,
        || format!("no compound matn {id}"),
    )?;
    Ok(Json(CompoundMatn { text }))
}

/// The matns compared with a master matn.
#[utoipa::path(get, path = "/v1/matn-comparisons/{master}", operation_id = "get_matn_comparisons", tag = "hadith",
    params(Master), responses((status = 200, description = "The comparisons", body = [Comparison]), ReadErrors))]
pub async fn matn_comparisons(
    State(s): State<AppState>,
    P(Master { master }): P<Master>,
) -> Result<Json<Vec<Comparison>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(matn_comparison::comparisons(c, master)?))
            .await?,
    ))
}
