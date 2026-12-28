//! The narrators: one narrator, his teachers, students (and his hadiths from a teacher), biography, name forms (and the
//! hadiths of one), books (and his hadith in one), the hadiths that name him in their text only, sayings and relations;
//! the totals; many by id (names, grades); the narrators in books or of a type of relation.

use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize};
use talib_core::criticism::{self, CriticGroup, SayRow};
use talib_core::narrators::{
    self, BiographyEntry, FormCount, ListedNarrator, Mentions, Narrator, PairForm, TeacherLink,
    Totals,
};
use talib_core::relations::{self, Classification, PairRelations, Relation, RelationPair};
use talib_core::sahih_words::sahih_words;
use talib_core::taqrib::{self, Verdict};
use utoipa::{IntoParams, ToSchema};

use crate::error::ApiError;
use crate::routes::{
    Id, Ids, LookupErrors, NarratorForm, NarratorInBook, NarratorPair, P, Q, ReadErrors,
    RelationType, StudentOf, found, id_list,
};
use crate::state::AppState;

/// A name form of a narrator.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct NameForm {
    pub id: i64,
    pub form_text_id: i64,
    pub text: Option<String>,
    pub frequency: Option<i64>,
}

/// A book with hadiths of a narrator: hadiths whose chains hold him.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct NarratorBook {
    pub book_id: i64,
    pub title: Option<String>,
    /// how many of the book's hadiths have him in a chain
    pub hadith_count: i64,
}

/// A narrator's name: the short name, or the full name when there is none.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct NarratorName {
    pub id: i64,
    pub name: Option<String>,
}

/// A narrator's grade, and Ibn Hajar's own words on him in the Taqrib.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct NarratorGrade {
    pub id: i64,
    pub grade: Verdict,
    /// Ibn Hajar's words as the Taqrib has them («ثقة حافظ», «صدوق يخطئ»); null when it has none
    pub rank_ibn_hajar: Option<String>,
}

/// A narrator with relations of a type, and how many.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct RelationTypeNarrator {
    pub narrator_id: i64,
    pub relations: i64,
}

/// A narrator: his names, dates, places, ranks, books and grade. His `hadiths_count` here is the number of hadiths
/// whose chains hold him, each once: the total of `/v1/narrators/{id}/books` and the source of the teachers' and
/// students' counts (the data's stored count, which counts the hadiths whose text names him, is left to the
/// catalog's views).
#[utoipa::path(get, path = "/v1/narrators/{id}", operation_id = "get_narrator", tag = "narrators", params(Id),
    responses((status = 200, description = "The narrator", body = Narrator), LookupErrors))]
pub async fn narrator(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Narrator>, ApiError> {
    Ok(Json(found(
        s.with_content(move |c| {
            let Some(mut n) = narrators::narrator(c, id)? else {
                return Ok(None);
            };
            n.hadiths_count = Some(narrators::chain_hadith_count(c, id)?);
            n.sahih_words = sahih_words(c, id)?;
            Ok(Some(n))
        })
        .await?,
        || format!("no narrator {id}"),
    )?))
}

/// Every narrator (30,087, in id order), each with all a list finds him by: his lineage, the name he is known by, and what
/// else he is called (his kunya, laqab, nisbas, and the forms the texts name him by). One answer, read once by a window
/// that filters it as the person types.
#[utoipa::path(get, path = "/v1/narrators", operation_id = "list_narrators", tag = "narrators",
    responses((status = 200, description = "By id", body = [ListedNarrator]), ReadErrors))]
pub async fn list(State(s): State<AppState>) -> Result<Json<Vec<ListedNarrator>>, ApiError> {
    Ok(Json(s.with_content(|c| Ok(narrators::listed(c)?)).await?))
}

/// A narrator's teachers: those he narrates from in the chains («روى عن»); one may be among his students too.
#[utoipa::path(get, path = "/v1/narrators/{id}/teachers", operation_id = "get_narrator_teachers",
    tag = "narrators", params(Id), responses((status = 200, description = "The links", body = [TeacherLink]), ReadErrors))]
pub async fn teachers(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<TeacherLink>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(narrators::teachers_of(c, id)?))
            .await?,
    ))
}

/// A narrator's students: those who narrate from him in the chains («روى عنه»); one may be among his teachers too.
#[utoipa::path(get, path = "/v1/narrators/{id}/students", operation_id = "get_narrator_students",
    tag = "narrators", params(Id), responses((status = 200, description = "The links", body = [TeacherLink]), ReadErrors))]
pub async fn students(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<TeacherLink>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(narrators::students_of(c, id)?))
            .await?,
    ))
}

/// The hadiths a narrator narrates from one of his teachers, as node ids, ascending: those with a chain in which the
/// teacher comes right before him, as many as the link's `hadiths_count` in `/v1/narrators/{id}/teachers` (but where
/// the data errs: a hadith with chains and no text is left out); a teacher's hadiths to a student are those of the
/// student from him. The window reads their texts a page at a time with `/v1/nodes/texts`.
#[utoipa::path(get, path = "/v1/narrators/{id}/teachers/{teacher}/hadiths", operation_id = "get_narrator_hadiths_from",
    tag = "narrators", params(StudentOf),
    responses((status = 200, description = "Node ids, ascending", body = [i64]), ReadErrors))]
pub async fn hadiths_from(
    State(s): State<AppState>,
    P(StudentOf { id, teacher }): P<StudentOf>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(narrators::hadiths_from(c, id, teacher)?))
            .await?,
    ))
}

/// The forms of transmission (حدثنا, أخبرنا, عن …) with which a narrator took from one of his teachers, each with the
/// hadiths in which he did (node ids, ascending), the most hadiths first: the hadiths of
/// `/v1/narrators/{id}/teachers/{teacher}/hadiths`, each under the forms of its chains (a hadith of two chains with two
/// forms under both). A form of no id (`form_id` null) is a chain that gives the pair no form.
#[utoipa::path(get, path = "/v1/narrators/{id}/teachers/{teacher}/hadiths/forms", operation_id = "get_narrator_hadiths_from_by_form",
    tag = "narrators", params(StudentOf),
    responses((status = 200, description = "The forms, the most hadiths first", body = [PairForm]), ReadErrors))]
pub async fn hadiths_from_by_form(
    State(s): State<AppState>,
    P(StudentOf { id, teacher }): P<StudentOf>,
) -> Result<Json<Vec<PairForm>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(narrators::forms_from(c, id, teacher)?))
            .await?,
    ))
}

/// The texts of a narrator's biography.
#[utoipa::path(get, path = "/v1/narrators/{id}/biography", operation_id = "get_narrator_biography",
    tag = "narrators", params(Id), responses((status = 200, description = "Node ids", body = [i64]), ReadErrors))]
pub async fn biography(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(narrators::biography_nodes(c, id)?))
            .await?,
    ))
}

/// A narrator's biography entries («ترجمته في الكتب») as the screen shows them: each with its book, part and page
/// (to cite and to open the book at the entry, as a saying's reference) and its text, in the order of the books'
/// authors' death, earliest first; the same year by node, the books with no year last.
/// `/v1/narrators/{id}/biography` gives the node ids alone, in node order.
#[utoipa::path(get, path = "/v1/narrators/{id}/biography/entries", operation_id = "get_narrator_biography_entries",
    tag = "narrators", params(Id), responses((status = 200, description = "The entries, by their authors' death",
    body = [BiographyEntry]), ReadErrors))]
pub async fn biography_entries(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<BiographyEntry>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(narrators::biography_entries(c, id)?))
            .await?,
    ))
}

/// A narrator's name forms as the screen shows them («صور الورود»): one per form with its rows' frequencies summed,
/// the most frequent first (a tie by the form's id), each with the
/// written shapes it sums. `/v1/narrators/{id}/name-forms` gives the rows one by one, in id order.
#[utoipa::path(get, path = "/v1/narrators/{id}/name-forms/summed", operation_id = "get_narrator_name_forms_summed",
    tag = "narrators", params(Id), responses((status = 200, description = "The forms, the most frequent first",
    body = [FormCount]), ReadErrors))]
pub async fn name_forms_summed(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<FormCount>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(narrators::name_forms_summed(c, id)?))
            .await?,
    ))
}

/// The hadiths where a narrator's name has one of his forms («صور الورود»), as node ids,
/// ascending, each once: those whose markup names him (`<راوي ربط="{id}" اسم="…">`) in one of the written shapes the
/// form sums, read from the markup index. The form's `frequency` counts occurrences, so a hadith naming him twice in
/// the form is one here; none for a form that is not his. The window reads their texts a page at a time with
/// `/v1/nodes/texts`.
#[utoipa::path(get, path = "/v1/narrators/{id}/name-forms/{form}/hadiths", operation_id = "get_narrator_form_hadiths",
    tag = "narrators", params(NarratorForm),
    responses((status = 200, description = "Node ids, ascending", body = [i64]), ReadErrors))]
pub async fn form_hadiths(
    State(s): State<AppState>,
    P(NarratorForm { id, form }): P<NarratorForm>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(narrators::form_hadiths(c, id, form)?))
            .await?,
    ))
}

/// The name forms of a narrator, in id order.
#[utoipa::path(get, path = "/v1/narrators/{id}/name-forms", operation_id = "get_narrator_name_forms",
    tag = "narrators", params(Id), responses((status = 200, description = "In id order", body = [NameForm]), ReadErrors))]
pub async fn name_forms(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<NameForm>>, ApiError> {
    let rows = s
        .with_content(move |c| Ok(narrators::name_forms(c, id)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, form_text_id, text, frequency)| NameForm {
                id,
                form_text_id,
                text,
                frequency,
            })
            .collect(),
    ))
}

/// The books of a narrator's hadiths, by book id: his hadiths are those whose chains hold him (each once, whatever
/// the number of its chains that do), as for his teachers and students; a hadith whose text names him and whose
/// chains do not is not one of them (`/v1/narrators/{id}/mentions`).
#[utoipa::path(get, path = "/v1/narrators/{id}/books", operation_id = "get_narrator_books", tag = "narrators",
    params(Id), responses((status = 200, description = "By book id", body = [NarratorBook]), ReadErrors))]
pub async fn books(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<NarratorBook>>, ApiError> {
    let rows = s
        .with_content(move |c| Ok(narrators::chain_books(c, id)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(book_id, title, hadith_count)| NarratorBook {
                book_id,
                title,
                hadith_count,
            })
            .collect(),
    ))
}

/// A narrator's hadiths in a book (those whose chains hold him), as node ids in the book's order: the ones
/// `/v1/narrators/{id}/books` counts for that book (none for a book it does not list). The window reads their texts
/// a page at a time with `/v1/nodes/texts`.
#[utoipa::path(get, path = "/v1/narrators/{id}/books/{book}/hadiths", operation_id = "get_narrator_book_hadiths",
    tag = "narrators", params(NarratorInBook),
    responses((status = 200, description = "Node ids, ascending", body = [i64]), ReadErrors))]
pub async fn book_hadiths(
    State(s): State<AppState>,
    P(NarratorInBook { id, book }): P<NarratorInBook>,
) -> Result<Json<Vec<i64>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(narrators::chain_hadiths_in_book(c, id, book)?))
            .await?,
    ))
}

/// The hadiths whose text names a narrator (`<راوي ربط="N">`) and whose chains do not hold him, by how they name him:
/// `mentioned` is «ذُكر في المتن», the hadiths he is in the story of; `others` names him as a narrator of a further
/// chain of the text, of a follow-up, or for a saying of his own, each with its `kind`. None of them is in
/// `/v1/narrators/{id}/books`. The window reads their texts a page at a time with `/v1/nodes/texts`.
#[utoipa::path(get, path = "/v1/narrators/{id}/mentions", operation_id = "get_narrator_mentions",
    tag = "narrators", params(Id),
    responses((status = 200, description = "Each list by node id, ascending", body = Mentions), ReadErrors))]
pub async fn mentions(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Mentions>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(narrators::mentions(c, id)?))
            .await?,
    ))
}

/// What the critics said about a narrator.
#[utoipa::path(get, path = "/v1/narrators/{id}/sayings", operation_id = "get_narrator_sayings", tag = "narrators",
    params(Id), responses((status = 200, description = "The sayings", body = [SayRow]), ReadErrors))]
pub async fn sayings(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<SayRow>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(criticism::sayings_of_narrator(c, id)?))
            .await?,
    ))
}

/// What the critics said about a narrator, as the screen shows it: by critic, the critics with a verdict
/// first, each critic's sayings in the order of their rows; a saying the data gives to several
/// critics once, under all of them; a critic's same words quoted by several books once, with every book's reference
/// (book, part, page, the hadith's number, and the node and passage to open). The 300 sayings the data gives no critic
/// come under the speaker the program finds, flagged `inferred`, or with no name, last.
#[utoipa::path(get, path = "/v1/narrators/{id}/sayings/by-critic", operation_id = "get_narrator_sayings_by_critic",
    tag = "narrators", params(Id), responses((status = 200, description = "The critics in order, each with his sayings",
    body = [CriticGroup]), ReadErrors))]
pub async fn sayings_by_critic(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<CriticGroup>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(criticism::sayings_by_critic(c, id)?))
            .await?,
    ))
}

/// The relations of a narrator to others.
#[utoipa::path(get, path = "/v1/narrators/{id}/relations", operation_id = "get_narrator_relations",
    tag = "narrators", params(Id), responses((status = 200, description = "The relations", body = [Relation]), ReadErrors))]
pub async fn relations(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<Relation>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(relations::from_first(c, id)?))
            .await?,
    ))
}

/// A narrator's classifications («تصنيفات خاصة»), as the screen shows them: the relation types he has, in the order of
/// their list, each with the sayings that establish it (each once, by critic with its references, as
/// `/v1/narrators/{id}/sayings/by-critic` gives them) and the second narrators its rows name (none for a row whose
/// second narrator is 0, the unidentified narrator).
#[utoipa::path(get, path = "/v1/narrators/{id}/relations/by-type", operation_id = "get_narrator_relations_by_type",
    tag = "narrators", params(Id), responses((status = 200, description = "The types in order, each with its sayings",
    body = [Classification]), ReadErrors))]
pub async fn relations_by_type(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<Classification>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(relations::classifications(c, id, None)?))
            .await?,
    ))
}

/// The narrators a narrator has classifications with, either way (he the first narrator of a row and the other the
/// second, or the other way), each with the types of their rows in the order of the types' list: the tags of his
/// teachers' and students' rows. Rows naming nobody (second narrator 0) or himself are left out.
#[utoipa::path(get, path = "/v1/narrators/{id}/relations/pairs", operation_id = "get_narrator_relation_pairs",
    tag = "narrators", params(Id), responses((status = 200, description = "The other narrators by id, each with his types",
    body = [RelationPair]), ReadErrors))]
pub async fn relation_pairs(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<Vec<RelationPair>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(relations::pairs(c, id)?))
            .await?,
    ))
}

/// The classifications between a narrator and another, both ways, as `/v1/narrators/{id}/relations/by-type` gives
/// them: `as_first` from the narrator's rows that name the other (his sayings), `as_second` from the other's rows that
/// name him (the other's sayings).
#[utoipa::path(get, path = "/v1/narrators/{id}/relations/with/{other}", operation_id = "get_narrator_relations_with",
    tag = "narrators", params(NarratorPair), responses((status = 200, description = "The types of both ways, each with its sayings",
    body = PairRelations), ReadErrors))]
pub async fn relations_with(
    State(s): State<AppState>,
    P(NarratorPair { id, other }): P<NarratorPair>,
) -> Result<Json<PairRelations>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(relations::between(c, id, other)?))
            .await?,
    ))
}

/// How many narrators the statistics screen counts.
#[utoipa::path(get, path = "/v1/narrators/totals", operation_id = "get_narrator_totals", tag = "narrators",
    responses((status = 200, description = "The totals", body = Totals), ReadErrors))]
pub async fn totals(State(s): State<AppState>) -> Result<Json<Totals>, ApiError> {
    Ok(Json(s.with_content(|c| Ok(narrators::totals(c)?)).await?))
}

/// The books whose narrators are asked.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct BooksParam {
    /// book ids, separated by commas
    pub books: String,
}

/// The narrators of some books.
#[utoipa::path(get, path = "/v1/narrators/in-books", operation_id = "get_narrators_in_books", tag = "narrators",
    params(BooksParam), responses((status = 200, description = "Narrator ids", body = [i64]), ReadErrors))]
pub async fn in_books(
    State(s): State<AppState>,
    Q(q): Q<BooksParam>,
) -> Result<Json<Vec<i64>>, ApiError> {
    let books = id_list("books", &q.books)?;
    Ok(Json(
        s.with_content(move |c| Ok(narrators::narrators_in_books(c, &books)?))
            .await?,
    ))
}

/// Narrators' names by id, in the order asked (an unknown id is left out).
#[utoipa::path(get, path = "/v1/narrators/names", operation_id = "get_narrator_names", tag = "narrators",
    params(Ids), responses((status = 200, description = "The names", body = [NarratorName]), ReadErrors))]
pub async fn names(
    State(s): State<AppState>,
    Q(q): Q<Ids>,
) -> Result<Json<Vec<NarratorName>>, ApiError> {
    let ids = id_list("ids", &q.ids)?;
    let rows = s
        .with_content(move |c| Ok(narrators::names_of(c, &ids)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, name)| NarratorName { id, name })
            .collect(),
    ))
}

/// Narrators' grades by id, with Ibn Hajar's words, in the order asked (an unknown id is left out).
#[utoipa::path(get, path = "/v1/narrators/grades", operation_id = "get_narrator_grades", tag = "narrators",
    params(Ids), responses((status = 200, description = "The grades", body = [NarratorGrade]), ReadErrors))]
pub async fn grades(
    State(s): State<AppState>,
    Q(q): Q<Ids>,
) -> Result<Json<Vec<NarratorGrade>>, ApiError> {
    let ids = id_list("ids", &q.ids)?;
    let rows = s
        .with_content(move |c| Ok(taqrib::verdicts_of(c, &ids)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|v| NarratorGrade {
                id: v.id,
                grade: v.verdict,
                rank_ibn_hajar: v.rank_ibn_hajar,
            })
            .collect(),
    ))
}

/// The narrators that have relations of a type, with how many, by narrator id.
#[utoipa::path(get, path = "/v1/relation-types/{relation_type}/narrators", operation_id = "get_relation_type_narrators",
    tag = "narrators", params(RelationType),
    responses((status = 200, description = "By narrator id", body = [RelationTypeNarrator]), ReadErrors))]
pub async fn of_relation_type(
    State(s): State<AppState>,
    P(RelationType { relation_type }): P<RelationType>,
) -> Result<Json<Vec<RelationTypeNarrator>>, ApiError> {
    let rows = s
        .with_content(move |c| Ok(relations::narrators_of_type(c, relation_type)?))
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(narrator_id, relations)| RelationTypeNarrator {
                narrator_id,
                relations,
            })
            .collect(),
    ))
}
