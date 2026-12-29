//! The scholars: the terms of criticism and the narrators criticised with one, the critics and their sayings, the
//! judges of hadith and their verdicts, the terminology's topics and what scholars said about them.

use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize};
use talib_core::criticism::{self, Critic, SayRow};
use talib_core::expressions::Saying as TopicSaying;
use talib_core::filter::Needle;
use talib_core::judgments::{self, Judgment, Scholar as JudgmentScholar};
use talib_core::{critics, expressions, lists, narrators};
use utoipa::{IntoParams, ToSchema};

use crate::error::ApiError;
use crate::routes::{
    Id, Ids, LookupErrors, P, Q, ReadErrors, Scholar, Term, Topic, found, id_list,
};
use crate::state::AppState;

/// A term of criticism.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct JarhTerm {
    pub id: i64,
    pub text: Option<String>,
    pub sort: Option<i64>,
    /// whether it is a softened term (Ibn Hajar's Taqrib)
    pub is_taqrib: Option<bool>,
}

/// A narrator criticised with a term, by the saying that does.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct JarhNarrator {
    pub narrator_id: i64,
    pub say_id: Option<i64>,
}

/// A scholar who criticised narrators, with how many of his sayings are recorded.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct CriticScholar {
    pub scholar_id: i64,
    pub name: Option<String>,
    pub sayings: i64,
}

/// A saying of a scholar about a narrator.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ScholarSaying {
    pub id: i64,
    pub narrator_id: i64,
    pub text: Option<String>,
}

/// A hadith with the verdict a scholar gave it.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct HadithVerdict {
    pub hadith_id: i64,
    /// The judgment the verdict is: `/v1/judgments?ids=` gives its references.
    pub judgment_id: i64,
    pub text: Option<String>,
}

/// The most verdicts a page holds (as `/v1/search`'s hits).
pub const MAX_VERDICTS: usize = 1000;
/// The verdicts a page holds when the request names none (the scholars' screen's page).
pub const DEFAULT_VERDICTS: usize = 20;

fn default_verdicts() -> usize {
    DEFAULT_VERDICTS
}

/// The page of a scholar's verdicts wanted, and what their text is filtered by.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct VerdictParams {
    /// the first verdict of the page, from 0 (default 0)
    #[serde(default)]
    pub offset: usize,
    /// the most verdicts in the page, 1 to 1000 (default 20)
    #[serde(default = "default_verdicts")]
    pub limit: usize,
    /// only the verdicts whose text holds every word of it, as the window's filters compare letters (no harakat or
    /// tatweel, one form of alef, ya and ta marbuta); all when left out or blank
    #[serde(default)]
    pub filter: Option<String>,
}

/// A page of a scholar's verdicts.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct VerdictPage {
    /// how many verdicts the filter finds in all (all of the scholar's without one)
    pub total: usize,
    /// the page's, in the order of the hadith
    pub verdicts: Vec<HadithVerdict>,
}

/// A scholar with sayings about the terminology's topics, and how many.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct TopicScholar {
    pub scholar_id: i64,
    pub sayings: i64,
}

/// A topic a scholar spoke about, with its text.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ScholarTopic {
    pub topic_node_id: i64,
    pub text: Option<String>,
}

/// Every term of criticism, in id order.
#[utoipa::path(get, path = "/v1/jarh-terms", operation_id = "get_jarh_terms", tag = "scholars",
    responses((status = 200, description = "In id order", body = [JarhTerm]), ReadErrors))]
pub async fn jarh_terms(State(s): State<AppState>) -> Result<Json<Vec<JarhTerm>>, ApiError> {
    let rows = s.with_content(|c| Ok(lists::jarh_terms(c)?)).await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, text, sort, is_taqrib)| JarhTerm {
                id,
                text,
                sort,
                is_taqrib,
            })
            .collect(),
    ))
}

/// The narrators criticised with a term.
#[utoipa::path(get, path = "/v1/jarh-terms/{term}/narrators", operation_id = "get_jarh_term_narrators",
    tag = "scholars", params(Term),
    responses((status = 200, description = "By narrator, then saying", body = [JarhNarrator]), ReadErrors))]
pub async fn criticised_with(
    State(s): State<AppState>,
    P(Term { term }): P<Term>,
) -> Result<Json<Vec<JarhNarrator>>, ApiError> {
    let rows = s
        .with_content(move |c| Ok(narrators::criticised_with(c, term)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(narrator_id, say_id)| JarhNarrator {
                narrator_id,
                say_id,
            })
            .collect(),
    ))
}

/// Every critic.
#[utoipa::path(get, path = "/v1/critics", operation_id = "get_critics", tag = "scholars",
    responses((status = 200, description = "The critics", body = [Critic]), ReadErrors))]
pub async fn critics(State(s): State<AppState>) -> Result<Json<Vec<Critic>>, ApiError> {
    Ok(Json(
        s.with_content(|c| Ok(criticism::all_critics(c)?)).await?,
    ))
}

/// The scholars who said something about narrators, the ones with most sayings first.
#[utoipa::path(get, path = "/v1/critics/scholars", operation_id = "get_critic_scholars", tag = "scholars",
    responses((status = 200, description = "Most sayings first", body = [CriticScholar]), ReadErrors))]
pub async fn critic_scholars(
    State(s): State<AppState>,
) -> Result<Json<Vec<CriticScholar>>, ApiError> {
    let rows = s
        .with_content(|c| Ok(critics::scholars_with_sayings(c)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(scholar_id, name, sayings)| CriticScholar {
                scholar_id,
                name,
                sayings,
            })
            .collect(),
    ))
}

/// What one scholar said about narrators (each saying once), by narrator.
#[utoipa::path(get, path = "/v1/critics/scholars/{scholar}/sayings", operation_id = "get_critic_sayings",
    tag = "scholars", params(Scholar),
    responses((status = 200, description = "By narrator", body = [ScholarSaying]), ReadErrors))]
pub async fn critic_sayings(
    State(s): State<AppState>,
    P(Scholar { scholar }): P<Scholar>,
) -> Result<Json<Vec<ScholarSaying>>, ApiError> {
    let rows = s
        .with_content(move |c| Ok(critics::sayings_of_scholar(c, scholar)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, narrator_id, text)| ScholarSaying {
                id,
                narrator_id,
                text,
            })
            .collect(),
    ))
}

/// Sayings about narrators by id, one row per (saying, critic), each with where it is quoted.
#[utoipa::path(get, path = "/v1/sayings", operation_id = "get_sayings", tag = "scholars", params(Ids),
    responses((status = 200, description = "The sayings", body = [SayRow]), ReadErrors))]
pub async fn sayings(
    State(s): State<AppState>,
    Q(q): Q<Ids>,
) -> Result<Json<Vec<SayRow>>, ApiError> {
    let ids = id_list("ids", &q.ids)?;
    Ok(Json(
        s.with_content(move |c| Ok(criticism::sayings_by_id(c, &ids)?))
            .await?,
    ))
}

/// A judgment on hadith, with its scholar's name and where it is said (book, part and page, the hadith's number, the
/// passage to mark).
#[utoipa::path(get, path = "/v1/judgments/{id}", operation_id = "get_judgment", tag = "scholars", params(Id),
    responses((status = 200, description = "The judgment", body = Judgment), LookupErrors))]
pub async fn judgment(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Judgment>, ApiError> {
    Ok(Json(found(
        s.with_content(move |c| Ok(judgments::judgment(c, id)?))
            .await?,
        || format!("no judgment {id}"),
    )?))
}

/// Judgments on hadith by id, each with its scholar's name and its references, in the order asked (an id asked twice
/// once, an id with no judgment left out): a page of a scholar's verdicts with where each is said.
#[utoipa::path(get, path = "/v1/judgments", operation_id = "get_judgments", tag = "scholars", params(Ids),
    responses((status = 200, description = "In the order asked", body = [Judgment]), ReadErrors))]
pub async fn judgments_by_id(
    State(s): State<AppState>,
    Q(q): Q<Ids>,
) -> Result<Json<Vec<Judgment>>, ApiError> {
    let ids = id_list("ids", &q.ids)?;
    Ok(Json(
        s.with_content(move |c| Ok(judgments::judgments_by_id(c, &ids)?))
            .await?,
    ))
}

/// The scholars who judged hadith.
#[utoipa::path(get, path = "/v1/judgments/scholars", operation_id = "get_judgment_scholars", tag = "scholars",
    responses((status = 200, description = "The scholars", body = [JudgmentScholar]), ReadErrors))]
pub async fn judgment_scholars(
    State(s): State<AppState>,
) -> Result<Json<Vec<JudgmentScholar>>, ApiError> {
    Ok(Json(s.with_content(|c| Ok(judgments::scholars(c)?)).await?))
}

/// A page of the hadith a scholar judged, each with his verdict and its judgment, in the order of the hadith (a
/// judgment tied to several hadith once for each), those whose verdict holds the filter's words; and how many.
#[utoipa::path(get, path = "/v1/judgments/scholars/{scholar}/verdicts", operation_id = "get_scholar_verdicts",
    tag = "scholars", params(Scholar, VerdictParams),
    responses(
        (status = 200, description = "The total and the page", body = VerdictPage),
        ReadErrors,
    ))]
pub async fn verdicts(
    State(s): State<AppState>,
    P(Scholar { scholar }): P<Scholar>,
    Q(q): Q<VerdictParams>,
) -> Result<Json<VerdictPage>, ApiError> {
    if !(1..=MAX_VERDICTS).contains(&q.limit) {
        return Err(ApiError::BadRequest(format!(
            "limit {} is not in 1-{MAX_VERDICTS}",
            q.limit
        )));
    }
    let filter = Needle::new(q.filter.as_deref().unwrap_or(""));
    let page = s
        .with_content(move |c| {
            Ok(judgments::verdicts_of_scholar(
                c, scholar, &filter, q.offset, q.limit,
            )?)
        })
        .await?;
    Ok(Json(VerdictPage {
        total: page.total,
        verdicts: page
            .verdicts
            .into_iter()
            .map(|(hadith_id, judgment_id, text)| HadithVerdict {
                hadith_id,
                judgment_id,
                text,
            })
            .collect(),
    }))
}

/// The scholars who have sayings about a topic of the hadith sciences, with how many, in id order.
#[utoipa::path(get, path = "/v1/topics/scholars", operation_id = "get_topic_scholars", tag = "scholars",
    responses((status = 200, description = "By scholar id", body = [TopicScholar]), ReadErrors))]
pub async fn topic_scholars(
    State(s): State<AppState>,
) -> Result<Json<Vec<TopicScholar>>, ApiError> {
    let rows = s
        .with_content(|c| Ok(expressions::scholars_of_topics(c)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(scholar_id, sayings)| TopicScholar {
                scholar_id,
                sayings,
            })
            .collect(),
    ))
}

/// The topics a scholar spoke about, one per topic and text.
#[utoipa::path(get, path = "/v1/topics/scholars/{scholar}", operation_id = "get_topics_of_scholar",
    tag = "scholars", params(Scholar),
    responses((status = 200, description = "By topic", body = [ScholarTopic]), ReadErrors))]
pub async fn topics_of_scholar(
    State(s): State<AppState>,
    P(Scholar { scholar }): P<Scholar>,
) -> Result<Json<Vec<ScholarTopic>>, ApiError> {
    let rows = s
        .with_content(move |c| Ok(expressions::topics_of_scholar(c, scholar)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(topic_node_id, text)| ScholarTopic {
                topic_node_id,
                text,
            })
            .collect(),
    ))
}

/// The scholar whose sayings are asked.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ScholarParam {
    /// the scholar's id
    pub scholar: i64,
}

/// The sayings of a scholar about a topic, in the order of their service texts, each with where it is said.
#[utoipa::path(get, path = "/v1/topics/{topic}/sayings", operation_id = "get_topic_sayings", tag = "scholars",
    params(Topic, ScholarParam),
    responses((status = 200, description = "The sayings", body = [TopicSaying]), ReadErrors))]
pub async fn topic_sayings(
    State(s): State<AppState>,
    P(Topic { topic }): P<Topic>,
    Q(q): Q<ScholarParam>,
) -> Result<Json<Vec<TopicSaying>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(expressions::sayings(c, topic, q.scholar)?))
            .await?,
    ))
}

/// The texts of a topic, each once: those listed for it and those that define it.
#[utoipa::path(get, path = "/v1/topics/{topic}/hits", operation_id = "get_topic_hits", tag = "scholars",
    params(Topic), responses((status = 200, description = "Node ids", body = [i64]), ReadErrors))]
pub async fn topic_hits(
    State(s): State<AppState>,
    P(Topic { topic }): P<Topic>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(expressions::hits(c, topic)?))
            .await?,
    ))
}

/// The service texts a controversy of a hadith points to (distinct, in id order).
#[utoipa::path(get, path = "/v1/topics/{topic}/controversy-services", operation_id = "get_controversy_services",
    tag = "scholars", params(Topic), responses((status = 200, description = "Node ids", body = [i64]), ReadErrors))]
pub async fn controversy_services(
    State(s): State<AppState>,
    P(Topic { topic }): P<Topic>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(expressions::controversy_services(c, topic)?))
            .await?,
    ))
}
