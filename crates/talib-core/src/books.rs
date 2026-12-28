//! The book lists: the categories, and the books under a category.

use rusqlite::{Connection, params_from_iter};

/// A category of the tree of book categories.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
#[schema(as = BookCategory)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub parent_id: i64,
    pub sibling_ord: i64,
}

/// A book in a category, with its author, as the book lists showed it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct BookListing {
    pub book_id: i64,
    pub title: String,
    pub category_id: i64,
    pub category_name: String,
    /// The category's parent, which the service-book list groups by.
    pub category_parent_id: i64,
    pub author_short_name: Option<String>,
    pub author_death_year: Option<i64>,
    /// The narrator the author is, for his card: of the 33 hadith books only.
    pub compiler_id: Option<i64>,
    pub default_hadith_id: Option<i64>,
    pub print1_edition: Option<String>,
    pub print2_edition: Option<String>,
    pub part_page_edition: Option<String>,
}

/// The children of a category in id order, the reading order (`parent_id` 0 for the roots).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn categories(conn: &Connection, parent_id: i64) -> rusqlite::Result<Vec<Category>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, parent_id, sibling_ord FROM category WHERE parent_id = ?1 ORDER BY id",
    )?;
    stmt.query_map([parent_id], |r| {
        Ok(Category {
            id: r.get(0)?,
            name: r.get(1)?,
            parent_id: r.get(2)?,
            sibling_ord: r.get(3)?,
        })
    })?
    .collect()
}

/// The categories below `root`, not `root` itself, in tree order (children by id, depth first).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn descendants(conn: &Connection, root: i64) -> rusqlite::Result<Vec<i64>> {
    let mut out = Vec::new();
    let mut stack: Vec<i64> = categories(conn, root)?
        .into_iter()
        .rev()
        .map(|c| c.id)
        .collect();
    while let Some(id) = stack.pop() {
        out.push(id);
        stack.extend(categories(conn, id)?.into_iter().rev().map(|c| c.id));
    }
    Ok(out)
}

/// The categories strictly inside the nested-set range `(left, right)`: the numbers of a depth-first walk of the
/// tree in sibling order (`sibling_ord`, then id), from 1, so that a category's range encloses its descendants'.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn categories_within(conn: &Connection, left: i64, right: i64) -> rusqlite::Result<Vec<i64>> {
    let mut stmt =
        conn.prepare("SELECT id FROM category WHERE parent_id = ?1 ORDER BY sibling_ord, id")?;
    let mut children = |parent: i64| -> rusqlite::Result<Vec<i64>> {
        stmt.query_map([parent], |r| r.get(0))?.collect()
    };
    let mut out = Vec::new();
    let mut counter = 0_i64;
    // (id, remaining children, left); the roots hang from the virtual parent 0
    let mut stack: Vec<(i64, std::vec::IntoIter<i64>, i64)> = Vec::new();
    stack.push((0, children(0)?.into_iter(), 0));
    while let Some(top) = stack.last_mut() {
        if let Some(next) = top.1.next() {
            counter += 1;
            stack.push((next, children(next)?.into_iter(), counter));
        } else {
            let (id, _, l) = stack.pop().expect("a frame was on top");
            if id != 0 {
                counter += 1;
                if l > left && counter < right {
                    out.push(id);
                }
            }
        }
    }
    Ok(out)
}

/// The books whose category is one of `category_ids`, in the lists' order (`sort_order`, then id).
/// A book without a known author is left out.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn books_in_categories(
    conn: &Connection,
    category_ids: &[i64],
) -> rusqlite::Result<Vec<BookListing>> {
    if category_ids.is_empty() {
        return Ok(Vec::new());
    }
    let marks = vec!["?"; category_ids.len()].join(",");
    let sql = format!(
        "SELECT b.id, b.title, c.id, c.name, c.parent_id, a.short_name, a.death_year, b.default_hadith_id,
                b.print1_edition, b.print2_edition, b.part_page_edition, b.compiler_id
         FROM book_category bc
         JOIN book b ON b.id = bc.book_id
         JOIN author a ON a.id = b.author_id
         JOIN category c ON c.id = bc.category_id
         WHERE c.id IN ({marks})
         ORDER BY b.sort_order, b.id, c.id"
    );
    let mut stmt = conn.prepare(&sql)?;
    stmt.query_map(params_from_iter(category_ids.iter()), |r| {
        Ok(BookListing {
            book_id: r.get(0)?,
            title: r.get(1)?,
            category_id: r.get(2)?,
            category_name: r.get(3)?,
            category_parent_id: r.get(4)?,
            author_short_name: r.get(5)?,
            author_death_year: r.get(6)?,
            default_hadith_id: r.get(7)?,
            print1_edition: r.get(8)?,
            print2_edition: r.get(9)?,
            part_page_edition: r.get(10)?,
            compiler_id: r.get::<_, Option<i64>>(11)?.filter(|&id| id > 0),
        })
    })?
    .collect()
}

/// The books of the categories below `root` (the hadith books under 2, the service books under 13).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn books_under(conn: &Connection, root: i64) -> rusqlite::Result<Vec<BookListing>> {
    books_in_categories(conn, &descendants(conn, root)?)
}

/// The printed editions a book's numbers refer to: (first edition, second edition).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn editions(
    conn: &Connection,
    book_id: i64,
) -> rusqlite::Result<Option<(Option<String>, Option<String>)>> {
    use rusqlite::OptionalExtension;
    conn.query_row(
        "SELECT print1_edition, print2_edition FROM book WHERE id = ?1",
        [book_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
}

/// A row of the book table, with every field.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, utoipa::ToSchema)]
pub struct BookRecord {
    pub id: i64,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub author_id: Option<i64>,
    pub compiler_id: Option<i64>,
    pub strength: Option<i64>,
    pub fame: Option<i64>,
    pub sort_order: Option<i64>,
    pub takhreej_book: Option<String>,
    pub takhreej_author: Option<String>,
    pub takhreej_author_death_year: Option<i64>,
    pub default_hadith_id: Option<i64>,
    pub card_info: Option<String>,
    pub print1_edition: Option<String>,
    pub print2_edition: Option<String>,
    pub part_page_edition: Option<String>,
}

/// One book.
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn book(conn: &Connection, id: i64) -> rusqlite::Result<Option<BookRecord>> {
    use rusqlite::OptionalExtension;
    conn.prepare_cached(
        "SELECT id, title, t(summary), author_id, compiler_id, strength, fame, sort_order, takhreej_book, takhreej_author,
                takhreej_author_death_year, default_hadith_id, t(card_info), print1_edition, print2_edition, part_page_edition
         FROM book WHERE id = ?1",
    )?
    .query_row([id],
        |r| {
            Ok(BookRecord {
                id: r.get(0)?,
                title: r.get(1)?,
                summary: r.get(2)?,
                author_id: r.get(3)?,
                compiler_id: r.get(4)?,
                strength: r.get(5)?,
                fame: r.get(6)?,
                sort_order: r.get(7)?,
                takhreej_book: r.get(8)?,
                takhreej_author: r.get(9)?,
                takhreej_author_death_year: r.get(10)?,
                default_hadith_id: r.get(11)?,
                card_info: r.get(12)?,
                print1_edition: r.get(13)?,
                print2_edition: r.get(14)?,
                part_page_edition: r.get(15)?,
            })
        },
    )
    .optional()
}

/// A book with its narrators count: (id, title, narrators count).
pub type NarratorCount = (i64, Option<String>, Option<i64>);

/// Every book with its narrators count: (id, title, narrators count).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn narrator_counts(conn: &Connection) -> rusqlite::Result<Vec<NarratorCount>> {
    conn.prepare(
        "SELECT id, title, narrators_count FROM book WHERE narrators_count IS NOT NULL ORDER BY id",
    )?
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
    .collect()
}

/// The summary of a book (decoded).
///
/// # Errors
/// [`rusqlite::Error`] when reading fails.
pub fn summary(conn: &Connection, id: i64) -> rusqlite::Result<Option<Option<String>>> {
    use rusqlite::OptionalExtension;
    conn.query_row("SELECT t(summary) FROM book WHERE id = ?1", [id], |r| {
        r.get(0)
    })
    .optional()
}

#[cfg(test)]
mod tests {
    use super::*;

    // roots 1 and 2; under 1, 4 (sibling 1) before 3 (sibling 2): numbered depth first 1 (1, 6), 4 (2, 3), 3 (4, 5),
    // 2 (7, 8)
    fn tree() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::schema::Schema::load().create(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO category (id, name, parent_id, sibling_ord) VALUES
               (1, 'a', 0, 1), (2, 'b', 0, 2), (3, 'c', 1, 2), (4, 'd', 1, 1)",
        )
        .unwrap();
        conn
    }

    #[test]
    fn the_categories_within_a_range_are_those_its_numbers_enclose_strictly() {
        let conn = tree();
        let within = |l, r| categories_within(&conn, l, r).unwrap();
        assert_eq!(within(0, 9), [4, 3, 1, 2]);
        assert_eq!(within(1, 6), [4, 3]);
        assert_eq!(within(1, 5), [4], "3 ends at 5, not inside");
        assert_eq!(within(2, 6), [3], "4 starts at 2, not inside");
        assert_eq!(within(2, 3), [] as [i64; 0]);
        assert_eq!(descendants(&conn, 1).unwrap(), [3, 4], "by id, depth first");
        assert_eq!(descendants(&conn, 0).unwrap(), [1, 3, 4, 2]);
    }
}
