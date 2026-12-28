//! The books: one book, its summary and printed editions, the narrators counted per book, the comparison of a book
//! with others, the categories of books and the books under one.

use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize};
use talib_core::books::{self, BookListing, BookRecord, Category};
use talib_core::takhreej;
use utoipa::{IntoParams, ToSchema};

use crate::error::ApiError;
use crate::routes::{Book, Id, LookupErrors, P, Q, ReadErrors, Root, found, id_list};
use crate::state::AppState;

/// A book's summary.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct BookSummary {
    /// decoded; null when the book has none
    pub summary: Option<String>,
}

/// The printed editions a book's numbers refer to.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct BookEditions {
    pub print1_edition: Option<String>,
    pub print2_edition: Option<String>,
}

/// A book with its narrators count.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct BookNarratorCount {
    pub id: i64,
    pub title: Option<String>,
    pub narrators_count: Option<i64>,
}

/// A row of the book table, with every field.
#[utoipa::path(get, path = "/v1/books/{id}", operation_id = "get_book", tag = "books", params(Id),
    responses((status = 200, description = "The book", body = BookRecord), LookupErrors))]
pub async fn book(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<BookRecord>, ApiError> {
    Ok(Json(found(
        s.with_content(move |c| Ok(books::book(c, id)?)).await?,
        || format!("no book {id}"),
    )?))
}

/// The summary of a book.
#[utoipa::path(get, path = "/v1/books/{id}/summary", operation_id = "get_book_summary", tag = "books", params(Id),
    responses((status = 200, description = "The summary", body = BookSummary), LookupErrors))]
pub async fn summary(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<BookSummary>, ApiError> {
    let summary = found(
        s.with_content(move |c| Ok(books::summary(c, id)?)).await?,
        || format!("no book {id}"),
    )?;
    Ok(Json(BookSummary { summary }))
}

/// The printed editions a book's numbers refer to.
#[utoipa::path(get, path = "/v1/books/{id}/editions", operation_id = "get_book_editions", tag = "books",
    params(Id), responses((status = 200, description = "The editions", body = BookEditions), LookupErrors))]
pub async fn editions(
    State(s): State<AppState>,
    P(Id { id }): P<Id>,
) -> Result<Json<BookEditions>, ApiError> {
    let (print1_edition, print2_edition) = found(
        s.with_content(move |c| Ok(books::editions(c, id)?)).await?,
        || format!("no book {id}"),
    )?;
    Ok(Json(BookEditions {
        print1_edition,
        print2_edition,
    }))
}

/// Every book that has a narrators count, by id.
#[utoipa::path(get, path = "/v1/books/narrator-counts", operation_id = "get_book_narrator_counts", tag = "books",
    responses((status = 200, description = "By book id", body = [BookNarratorCount]), ReadErrors))]
pub async fn narrator_counts(
    State(s): State<AppState>,
) -> Result<Json<Vec<BookNarratorCount>>, ApiError> {
    let rows = s.with_content(|c| Ok(books::narrator_counts(c)?)).await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, title, narrators_count)| BookNarratorCount {
                id,
                title,
                narrators_count,
            })
            .collect(),
    ))
}

/// Which hadith of a comparison of books to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Show {
    /// the book's hadith every other book also reports
    Agreed,
    /// the book's hadith none of the others reports
    Additions,
}

/// The comparison of a book with others.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CompareParams {
    /// the other books' ids, separated by commas
    pub with: String,
    #[param(inline)]
    pub show: Show,
    /// only the texts: without the titles of the book, its parts and its chapters, which the additions hold otherwise
    #[serde(default)]
    pub texts_only: bool,
}

/// The hadith of a book that every one of the others also reports, or that none of them reports, ascending
/// («متفق وزوائد المصنفات»).
#[utoipa::path(get, path = "/v1/books/{book}/compare", operation_id = "compare_books", tag = "books",
    params(Book, CompareParams),
    responses((status = 200, description = "Hadith ids, ascending", body = [i64]), ReadErrors))]
pub async fn compare(
    State(s): State<AppState>,
    P(Book { book }): P<Book>,
    Q(q): Q<CompareParams>,
) -> Result<Json<Vec<i64>>, ApiError> {
    let others = id_list("with", &q.with)?;
    let agreed = q.show == Show::Agreed;
    Ok(Json(
        s.with_content(move |c| {
            Ok(takhreej::compare_books(
                c,
                agreed,
                book,
                &others,
                q.texts_only,
            )?)
        })
        .await?,
    ))
}

/// The categories under one.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ParentParam {
    /// the parent category; 0 or left out: the top ones
    #[serde(default)]
    pub parent: i64,
}

/// The categories of books under a category, in order.
#[utoipa::path(get, path = "/v1/book-categories", operation_id = "get_book_categories", tag = "books",
    params(ParentParam), responses((status = 200, description = "In order", body = [Category]), ReadErrors))]
pub async fn categories(
    State(s): State<AppState>,
    Q(q): Q<ParentParam>,
) -> Result<Json<Vec<Category>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(books::categories(c, q.parent)?))
            .await?,
    ))
}

/// The books in a category and every category under it.
#[utoipa::path(get, path = "/v1/book-categories/{root}/books", operation_id = "get_books_under", tag = "books",
    params(Root), responses((status = 200, description = "The books", body = [BookListing]), ReadErrors))]
pub async fn books_under(
    State(s): State<AppState>,
    P(Root { root }): P<Root>,
) -> Result<Json<Vec<BookListing>>, ApiError> {
    Ok(Json(
        s.with_content(move |c| Ok(books::books_under(c, root)?))
            .await?,
    ))
}
