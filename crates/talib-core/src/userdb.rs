//! `user.db`: the user's own data (comments with their categories, saved scopes, settings), kept apart from
//! the read-only `content.db` so that a content update never touches it.
//!
//! The schema is versioned with `PRAGMA user_version`; every migration has an `up` and a `down`.

use std::path::Path;

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::nodes::TextRef;

/// Errors of the user database.
#[derive(Debug, Error)]
pub enum UserDbError {
    /// SQLite failed.
    #[error("user database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// The file was made by a newer version of the app.
    #[error("user.db has schema version {found}, this app knows up to {known}")]
    TooNew {
        /// Version in the file.
        found: u32,
        /// Highest version this build knows.
        known: u32,
    },
    /// A requested version does not exist.
    #[error("no schema version {0}")]
    NoSuchVersion(u32),
    /// Another category (or scope) already has the name, both trimmed of the spaces around them.
    #[error("a {kind} named «{name}» already exists")]
    NameTaken {
        /// `category` or `scope`.
        kind: &'static str,
        /// The name asked for, trimmed.
        name: String,
    },
    /// A category cannot go under itself or under one of the categories it holds (a cycle).
    #[error("category {id} cannot go under category {parent}: it is that category or holds it")]
    Cycle {
        /// The category moved.
        id: i64,
        /// The parent asked for.
        parent: i64,
    },
}

struct Migration {
    up: &'static str,
    down: &'static str,
}

/// Version 1: comment categories, comments, scopes, settings. Version 2: the import of another file's data.
/// Version 3: what a comment keeps of its text ([`TextRef`]).
const MIGRATIONS: &[Migration] = &[
    Migration {
        up: "
        CREATE TABLE comment_category (
            id        INTEGER PRIMARY KEY,
            parent_id INTEGER REFERENCES comment_category(id) ON DELETE CASCADE,
            name      TEXT NOT NULL
        );
        CREATE TABLE comment (
            id          INTEGER PRIMARY KEY,
            category_id INTEGER NOT NULL REFERENCES comment_category(id) ON DELETE CASCADE,
            node_id     INTEGER NOT NULL,
            label       TEXT NOT NULL DEFAULT '',
            body        TEXT NOT NULL,
            created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        );
        CREATE INDEX comment_node ON comment(node_id);
        CREATE INDEX comment_category_ix ON comment(category_id);
        CREATE TABLE scope (
            id         INTEGER PRIMARY KEY,
            name       TEXT NOT NULL UNIQUE,
            book_kind  INTEGER NOT NULL,
            definition TEXT NOT NULL DEFAULT ''
        );
        CREATE TABLE setting (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        ) WITHOUT ROWID;
    ",
        down: "
        DROP TABLE setting;
        DROP TABLE scope;
        DROP TABLE comment;
        DROP TABLE comment_category;
    ",
    },
    Migration {
        up: "
        ALTER TABLE comment_category ADD COLUMN source_id TEXT;
        ALTER TABLE comment ADD COLUMN node_known INTEGER;
        CREATE TABLE import_log (
            sha256      TEXT PRIMARY KEY,
            file        TEXT NOT NULL,
            categories  INTEGER NOT NULL,
            comments    INTEGER NOT NULL,
            scopes      INTEGER NOT NULL,
            imported_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        ) WITHOUT ROWID;
    ",
        down: "
        DROP TABLE import_log;
        ALTER TABLE comment DROP COLUMN node_known;
        ALTER TABLE comment_category DROP COLUMN source_id;
    ",
    },
    Migration {
        up: "
        ALTER TABLE comment ADD COLUMN book_id INTEGER;
        ALTER TABLE comment ADD COLUMN book_title TEXT;
        ALTER TABLE comment ADD COLUMN hadith_number TEXT;
        ALTER TABLE comment ADD COLUMN text_start TEXT;
    ",
        down: "
        ALTER TABLE comment DROP COLUMN text_start;
        ALTER TABLE comment DROP COLUMN hadith_number;
        ALTER TABLE comment DROP COLUMN book_title;
        ALTER TABLE comment DROP COLUMN book_id;
    ",
    },
];

/// The highest schema version this build knows.
#[must_use]
pub fn latest_version() -> u32 {
    u32::try_from(MIGRATIONS.len()).unwrap_or(u32::MAX)
}

/// A comment category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = UserCategory)]
pub struct Category {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    /// The category's id in the file a version up to 0.8.2 imported it from.
    #[serde(default)]
    pub source_id: Option<String>,
}

/// A comment on a text node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = UserComment)]
pub struct Comment {
    pub id: i64,
    pub category_id: i64,
    pub node_id: i64,
    pub label: String,
    pub body: String,
    /// Whether content.db has the node (imported comments; `None` when not checked).
    #[serde(default)]
    pub node_known: Option<i64>,
    /// When it was written (UTC, ISO 8601); a backup without it gets the time of the restore.
    #[serde(default)]
    pub created_at: String,
    /// What tells its text without our id; null in a backup of a version up to 0.8.3, and where content.db has no such
    /// text.
    #[serde(default)]
    pub text: Option<TextRef>,
}

/// A saved search scope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = UserScope)]
pub struct Scope {
    pub id: i64,
    pub name: String,
    pub book_kind: i64,
    pub definition: String,
}

/// A file that a version up to 0.8.2 imported (no version does now): kept as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ImportLog {
    pub sha256: String,
    pub file: String,
    pub categories: i64,
    pub comments: i64,
    pub scopes: i64,
    pub imported_at: String,
}

/// Everything in user.db: what [`UserDb::backup`] gives and [`UserDb::restore`] puts back. The file the window saves has
/// two things more, which user.db does not hold: `saved_at` and `window` (null in an answer).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = UserData)]
pub struct Backup {
    pub categories: Vec<Category>,
    pub comments: Vec<Comment>,
    pub scopes: Vec<Scope>,
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
    #[serde(default)]
    pub import_log: Vec<ImportLog>,
    /// when the window saved it (UTC, ISO 8601)
    #[serde(default)]
    pub saved_at: Option<String>,
    /// what the window keeps of its own, by its keys: its settings, the place in each book, the past searches
    #[serde(default)]
    pub window: Option<BTreeMap<String, String>>,
}

const COMMENT_COLUMNS: &str = "id, category_id, node_id, label, body, node_known, created_at, book_id, book_title, hadith_number, text_start";

fn comment_of(r: &rusqlite::Row<'_>) -> rusqlite::Result<Comment> {
    Ok(Comment {
        id: r.get(0)?,
        category_id: r.get(1)?,
        node_id: r.get(2)?,
        label: r.get(3)?,
        body: r.get(4)?,
        node_known: r.get(5)?,
        created_at: r.get(6)?,
        text: match r.get(7)? {
            None => None,
            Some(book_id) => Some(TextRef {
                book_id,
                book_title: r.get(8)?,
                number: r.get(9)?,
                start: r.get::<_, Option<String>>(10)?.unwrap_or_default(),
            }),
        },
    })
}

/// The user database.
#[derive(Debug)]
pub struct UserDb {
    conn: Connection,
}

impl UserDb {
    /// Opens (creating if needed) the database and migrates it to the latest version.
    ///
    /// # Errors
    /// [`UserDbError`] when the file cannot be opened or was made by a newer version.
    pub fn open(path: &Path) -> Result<Self, UserDbError> {
        Self::from_connection(Connection::open(path)?)
    }

    /// An in-memory database, for tests.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn open_in_memory() -> Result<Self, UserDbError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(conn: Connection) -> Result<Self, UserDbError> {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
        let mut db = Self { conn };
        let found = db.version()?;
        if found > latest_version() {
            return Err(UserDbError::TooNew {
                found,
                known: latest_version(),
            });
        }
        db.migrate_to(latest_version())?;
        Ok(db)
    }

    /// The schema version of the file.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn version(&self) -> Result<u32, UserDbError> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))?)
    }

    /// Migrates up or down to `target`, one version at a time, each in a transaction.
    ///
    /// # Errors
    /// [`UserDbError::NoSuchVersion`] for a version beyond the latest, or a SQLite error (the failing step is rolled back).
    pub fn migrate_to(&mut self, target: u32) -> Result<(), UserDbError> {
        if target > latest_version() {
            return Err(UserDbError::NoSuchVersion(target));
        }
        loop {
            // the version is read inside a write transaction: two instances opening the same old file migrate it
            // once, the second finds it done
            let tx = self
                .conn
                .transaction_with_behavior(TransactionBehavior::Immediate)?;
            let cur: u32 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
            if cur == target {
                return Ok(());
            }
            let (sql, next) = if cur < target {
                (MIGRATIONS[cur as usize].up, cur + 1)
            } else {
                (MIGRATIONS[(cur - 1) as usize].down, cur - 1)
            };
            tx.execute_batch(sql)?;
            tx.execute_batch(&format!("PRAGMA user_version = {next}"))?;
            tx.commit()?;
        }
    }

    /// Refuses a name that another record of `table` (other than `except`) has: the names are compared trimmed of the
    /// spaces around them. The check is here, not a UNIQUE constraint, so that categories of the same name already in
    /// a file (an import by an earlier version kept its categories as they were) still open and work.
    fn refuse_taken(
        &self,
        kind: &'static str,
        table: &str,
        name: &str,
        except: Option<i64>,
    ) -> Result<(), UserDbError> {
        let mut st = self
            .conn
            .prepare_cached(&format!("SELECT id, name FROM {table}"))?;
        let mut rows = st.query([])?;
        while let Some(r) = rows.next()? {
            let (id, other): (i64, String) = (r.get(0)?, r.get(1)?);
            if Some(id) != except && other.trim() == name {
                return Err(UserDbError::NameTaken {
                    kind,
                    name: name.to_owned(),
                });
            }
        }
        Ok(())
    }

    /// Adds a comment category, its name trimmed; returns its id.
    ///
    /// # Errors
    /// [`UserDbError::NameTaken`] when another category has the name; [`UserDbError`] if SQLite fails (for example
    /// an unknown parent).
    pub fn add_category(&self, parent: Option<i64>, name: &str) -> Result<i64, UserDbError> {
        let name = name.trim();
        self.refuse_taken("category", "comment_category", name, None)?;
        self.conn.execute(
            "INSERT INTO comment_category(parent_id, name) VALUES (?1, ?2)",
            params![parent, name],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Renames a comment category, the name trimmed (to its own name: allowed, also where another category already
    /// shares it); false when there is no such category.
    ///
    /// # Errors
    /// [`UserDbError::NameTaken`] when another category has the name; [`UserDbError`] if SQLite fails.
    pub fn rename_category(&self, id: i64, name: &str) -> Result<bool, UserDbError> {
        let name = name.trim();
        let current: Option<String> = self
            .conn
            .query_row(
                "SELECT name FROM comment_category WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .optional()?;
        let Some(current) = current else {
            return Ok(false);
        };
        // its own name is no other's, even where another category already shares it
        if current.trim() != name {
            self.refuse_taken("category", "comment_category", name, Some(id))?;
        }
        Ok(self.conn.execute(
            "UPDATE comment_category SET name = ?2 WHERE id = ?1",
            params![id, name],
        )? > 0)
    }

    /// Moves a comment category, with the categories and comments it holds, under `parent` (`None`: to the top);
    /// false when there is no such category.
    ///
    /// # Errors
    /// [`UserDbError::Cycle`] when `parent` is the category itself or one it holds, at any depth; [`UserDbError`] if
    /// SQLite fails (for example a parent that does not exist: a constraint).
    pub fn move_category(&self, id: i64, parent: Option<i64>) -> Result<bool, UserDbError> {
        if let Some(parent) = parent {
            // the category and every one under it; UNION (not ALL) ends also on a cycle already in a file
            let holds: bool = self.conn.query_row(
                "WITH RECURSIVE held(id) AS (
                     SELECT ?1
                     UNION SELECT c.id FROM comment_category c JOIN held ON c.parent_id = held.id
                 )
                 SELECT EXISTS (SELECT 1 FROM held WHERE id = ?2)",
                params![id, parent],
                |r| r.get(0),
            )?;
            if holds {
                let exists: bool = self.conn.query_row(
                    "SELECT EXISTS (SELECT 1 FROM comment_category WHERE id = ?1)",
                    [id],
                    |r| r.get(0),
                )?;
                if !exists {
                    return Ok(false);
                }
                return Err(UserDbError::Cycle { id, parent });
            }
        }
        Ok(self.conn.execute(
            "UPDATE comment_category SET parent_id = ?2 WHERE id = ?1",
            params![id, parent],
        )? > 0)
    }

    /// Adds a comment on a text node, with what tells the text (`None`: not known now); returns its id.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails (for example an unknown category).
    pub fn add_comment(
        &self,
        category: i64,
        node_id: i64,
        label: &str,
        body: &str,
        text: Option<&TextRef>,
    ) -> Result<i64, UserDbError> {
        self.conn.execute(
            "INSERT INTO comment(category_id, node_id, label, body, book_id, book_title, hadith_number, text_start)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                category,
                node_id,
                label,
                body,
                text.map(|t| t.book_id),
                text.and_then(|t| t.book_title.as_deref()),
                text.and_then(|t| t.number.as_deref()),
                text.map(|t| t.start.as_str()),
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// The nodes of the comments that do not say yet which text they are on (written by a version up to 0.8.3, or on a
    /// text content.db did not have), each once.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn nodes_without_text(&self) -> Result<Vec<i64>, UserDbError> {
        Ok(self
            .conn
            .prepare_cached(
                "SELECT DISTINCT node_id FROM comment WHERE book_id IS NULL ORDER BY node_id",
            )?
            .query_map([], |r| r.get(0))?
            .collect::<Result<_, _>>()?)
    }

    /// Gives the comments on these nodes what tells their text, in one transaction. One that has it keeps its own: it
    /// was taken when the comment was written, and stays right when the ids of the texts change.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn fill_texts(&mut self, texts: &[(i64, TextRef)]) -> Result<(), UserDbError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        for (node, t) in texts {
            tx.prepare_cached(
                "UPDATE comment SET book_id = ?2, book_title = ?3, hadith_number = ?4, text_start = ?5
                 WHERE node_id = ?1 AND book_id IS NULL",
            )?
            .execute(params![node, t.book_id, t.book_title, t.number, t.start])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The comments on a node, oldest first.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn comments_of(&self, node_id: i64) -> Result<Vec<Comment>, UserDbError> {
        let mut st = self.conn.prepare_cached(&format!(
            "SELECT {COMMENT_COLUMNS} FROM comment WHERE node_id = ?1 ORDER BY id"
        ))?;
        Ok(st
            .query_map([node_id], comment_of)?
            .collect::<Result<_, _>>()?)
    }

    /// The comment categories, in the order they were made.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn categories(&self) -> Result<Vec<Category>, UserDbError> {
        let mut st = self.conn.prepare_cached(
            "SELECT id, parent_id, name, source_id FROM comment_category ORDER BY id",
        )?;
        Ok(st
            .query_map([], |r| {
                Ok(Category {
                    id: r.get(0)?,
                    parent_id: r.get(1)?,
                    name: r.get(2)?,
                    source_id: r.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?)
    }

    /// The saved scopes, in the order they were saved.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn scopes(&self) -> Result<Vec<Scope>, UserDbError> {
        let mut st = self
            .conn
            .prepare_cached("SELECT id, name, book_kind, definition FROM scope ORDER BY id")?;
        Ok(st
            .query_map([], |r| {
                Ok(Scope {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    book_kind: r.get(2)?,
                    definition: r.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?)
    }

    /// Everything in the file, for a backup ([`UserDb::restore`] reads it back).
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn backup(&self) -> Result<Backup, UserDbError> {
        let comments = self
            .conn
            .prepare(&format!(
                "SELECT {COMMENT_COLUMNS} FROM comment ORDER BY id"
            ))?
            .query_map([], comment_of)?
            .collect::<Result<_, _>>()?;
        let settings = self
            .conn
            .prepare("SELECT key, value FROM setting ORDER BY key")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?;
        let import_log = self
            .conn
            .prepare("SELECT sha256, file, categories, comments, scopes, imported_at FROM import_log ORDER BY imported_at, sha256")?
            .query_map([], |r| {
                Ok(ImportLog {
                    sha256: r.get(0)?,
                    file: r.get(1)?,
                    categories: r.get(2)?,
                    comments: r.get(3)?,
                    scopes: r.get(4)?,
                    imported_at: r.get(5)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(Backup {
            categories: self.categories()?,
            comments,
            scopes: self.scopes()?,
            settings,
            import_log,
            saved_at: None,
            window: None,
        })
    }

    /// Replaces everything in the file with a backup, in one transaction (on an error nothing changes).
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails (for example a comment whose category is not in the backup).
    pub fn restore(&mut self, b: &Backup) -> Result<(), UserDbError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        // a category may name a parent written after it; the keys are checked at the commit
        tx.execute_batch(
            "PRAGMA defer_foreign_keys = ON;
             DELETE FROM comment; DELETE FROM comment_category; DELETE FROM scope; DELETE FROM setting;
             DELETE FROM import_log;",
        )?;
        for c in &b.categories {
            tx.execute(
                "INSERT INTO comment_category(id, parent_id, name, source_id) VALUES (?1, ?2, ?3, ?4)",
                params![c.id, c.parent_id, c.name, c.source_id],
            )?;
        }
        for c in &b.comments {
            tx.execute(
                "INSERT INTO comment(id, category_id, node_id, label, body, node_known, created_at, book_id, book_title,
                                     hadith_number, text_start)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, COALESCE(NULLIF(?7, ''), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')), ?8, ?9,
                         ?10, ?11)",
                params![
                    c.id,
                    c.category_id,
                    c.node_id,
                    c.label,
                    c.body,
                    c.node_known,
                    c.created_at,
                    c.text.as_ref().map(|t| t.book_id),
                    c.text.as_ref().and_then(|t| t.book_title.as_deref()),
                    c.text.as_ref().and_then(|t| t.number.as_deref()),
                    c.text.as_ref().map(|t| t.start.as_str()),
                ],
            )?;
        }
        for s in &b.scopes {
            tx.execute(
                "INSERT INTO scope(id, name, book_kind, definition) VALUES (?1, ?2, ?3, ?4)",
                params![s.id, s.name, s.book_kind, s.definition],
            )?;
        }
        for (k, v) in &b.settings {
            tx.execute(
                "INSERT INTO setting(key, value) VALUES (?1, ?2)",
                params![k, v],
            )?;
        }
        for l in &b.import_log {
            tx.execute(
                "INSERT INTO import_log(sha256, file, categories, comments, scopes, imported_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    l.sha256,
                    l.file,
                    l.categories,
                    l.comments,
                    l.scopes,
                    l.imported_at
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Changes the label and body of a comment, and moves it to `category` when one is given (`None`: it stays in its
    /// own; a comment is always in a category); false when there is no such comment.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails (for example a category that does not exist: a constraint).
    pub fn update_comment(
        &self,
        id: i64,
        category: Option<i64>,
        label: &str,
        body: &str,
    ) -> Result<bool, UserDbError> {
        Ok(self.conn.execute(
            "UPDATE comment SET label = ?2, body = ?3, category_id = COALESCE(?4, category_id) WHERE id = ?1",
            params![id, label, body, category],
        )? > 0)
    }

    /// Deletes a comment; false when there is no such comment.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn delete_comment(&self, id: i64) -> Result<bool, UserDbError> {
        Ok(self
            .conn
            .execute("DELETE FROM comment WHERE id = ?1", [id])?
            > 0)
    }

    /// Deletes a category with its comments and sub-categories; false when there is no such category.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn delete_category(&self, id: i64) -> Result<bool, UserDbError> {
        Ok(self
            .conn
            .execute("DELETE FROM comment_category WHERE id = ?1", [id])?
            > 0)
    }

    /// Deletes a saved scope; false when there is no such scope.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn delete_scope(&self, id: i64) -> Result<bool, UserDbError> {
        Ok(self.conn.execute("DELETE FROM scope WHERE id = ?1", [id])? > 0)
    }

    /// Stores a setting, replacing an earlier value.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), UserDbError> {
        self.conn.execute("INSERT INTO setting(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value", params![key, value])?;
        Ok(())
    }

    /// A setting, if stored.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn setting(&self, key: &str) -> Result<Option<String>, UserDbError> {
        Ok(self
            .conn
            .query_row("SELECT value FROM setting WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()?)
    }

    /// Saves a named scope, its name trimmed; returns its id.
    ///
    /// # Errors
    /// [`UserDbError::NameTaken`] when another scope has the name (compared trimmed, as categories' are; user.db's
    /// UNIQUE on the name stays under it); [`UserDbError`] if SQLite fails.
    pub fn add_scope(
        &self,
        name: &str,
        book_kind: i64,
        definition: &str,
    ) -> Result<i64, UserDbError> {
        let name = name.trim();
        self.refuse_taken("scope", "scope", name, None)?;
        self.conn.execute(
            "INSERT INTO scope(name, book_kind, definition) VALUES (?1, ?2, ?3)",
            params![name, book_kind, definition],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Changes a saved scope's name (trimmed) and books; false when there is no such scope. Its own name is allowed,
    /// as a category's is.
    ///
    /// # Errors
    /// [`UserDbError::NameTaken`] when another scope has the name; [`UserDbError`] if SQLite fails.
    pub fn update_scope(
        &self,
        id: i64,
        name: &str,
        book_kind: i64,
        definition: &str,
    ) -> Result<bool, UserDbError> {
        let name = name.trim();
        let current: Option<String> = self
            .conn
            .query_row("SELECT name FROM scope WHERE id = ?1", [id], |r| r.get(0))
            .optional()?;
        let Some(current) = current else {
            return Ok(false);
        };
        // its own name is kept as stored: an imported name with spaces around it may sit beside the trimmed one,
        // which user.db's UNIQUE would refuse to make two of
        let name = if current.trim() == name {
            current
        } else {
            self.refuse_taken("scope", "scope", name, Some(id))?;
            name.to_owned()
        };
        Ok(self.conn.execute(
            "UPDATE scope SET name = ?2, book_kind = ?3, definition = ?4 WHERE id = ?1",
            params![id, name, book_kind, definition],
        )? > 0)
    }

    /// Names of the saved scopes, in alphabetical order.
    ///
    /// # Errors
    /// [`UserDbError`] if SQLite fails.
    pub fn scope_names(&self) -> Result<Vec<String>, UserDbError> {
        let mut st = self.conn.prepare("SELECT name FROM scope ORDER BY name")?;
        let rows = st.query_map([], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bodies(db: &UserDb, node: i64) -> Vec<String> {
        db.comments_of(node)
            .unwrap()
            .into_iter()
            .map(|c| c.body)
            .collect()
    }

    #[test]
    fn a_backup_restores_every_record_and_setting() {
        let db = UserDb::open_in_memory().unwrap();
        let parent = db.add_category(None, "أ").unwrap();
        let child = db.add_category(Some(parent), "ب").unwrap();
        db.add_comment(child, 9, "ل", "نص", None).unwrap();
        db.add_scope("م", 1, "<x/>").unwrap();
        db.set_setting("font", "Amiri").unwrap();
        let backup = db.backup().unwrap();
        assert!(!backup.comments[0].created_at.is_empty());
        // through JSON, as `GET /v1/user/export` writes it and `POST /v1/user/restore` reads it
        let json = serde_json::to_string(&db.backup().unwrap()).unwrap();
        let read: Backup = serde_json::from_str(&json).unwrap();
        let mut other = UserDb::open_in_memory().unwrap();
        other.add_category(None, "يمحى").unwrap();
        other.restore(&read).unwrap();
        assert_eq!(other.backup().unwrap(), backup);
        assert_eq!(other.comments_of(9).unwrap()[0].label, "ل");
        assert_eq!(other.setting("font").unwrap().as_deref(), Some("Amiri"));
    }

    #[test]
    fn a_broken_backup_changes_nothing() {
        let mut db = UserDb::open_in_memory().unwrap();
        db.add_category(None, "باق").unwrap();
        let before = db.backup().unwrap();
        let mut bad = Backup::default();
        bad.comments.push(Comment {
            id: 1,
            category_id: 99,
            node_id: 1,
            label: String::new(),
            body: "x".into(),
            node_known: None,
            created_at: String::new(),
            text: None,
        });
        assert!(db.restore(&bad).is_err());
        assert_eq!(db.backup().unwrap(), before);
    }

    #[test]
    fn two_openings_of_an_old_file_migrate_it_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("user.db");
        {
            let mut db = UserDb::open(&path).unwrap();
            db.migrate_to(1).unwrap();
        }
        let opened: Vec<_> = std::thread::scope(|s| {
            let a = s.spawn(|| UserDb::open(&path).map(|_| ()));
            let b = s.spawn(|| UserDb::open(&path).map(|_| ()));
            vec![a.join().unwrap(), b.join().unwrap()]
        });
        assert!(opened.iter().all(Result::is_ok), "{opened:?}");
        assert_eq!(
            UserDb::open(&path).unwrap().version().unwrap(),
            latest_version()
        );
    }

    fn text(start: &str) -> TextRef {
        TextRef {
            book_id: 1,
            book_title: Some("كتاب".into()),
            number: Some("7".into()),
            start: start.into(),
        }
    }

    #[test]
    fn a_comment_keeps_its_text_and_one_without_gets_it_once() {
        let mut db = UserDb::open_in_memory().unwrap();
        let cat = db.add_category(None, "c").unwrap();
        db.add_comment(cat, 5, "", "معه", Some(&text("الأول")))
            .unwrap();
        db.add_comment(cat, 6, "", "دونه", None).unwrap();
        db.add_comment(cat, 7, "", "لا نص له", None).unwrap();
        assert_eq!(db.nodes_without_text().unwrap(), [6, 7]);
        db.fill_texts(&[(5, text("غيره")), (6, text("الثاني"))])
            .unwrap();
        let texts: Vec<_> = db
            .backup()
            .unwrap()
            .comments
            .into_iter()
            .map(|c| c.text.map(|t| t.start))
            .collect();
        assert_eq!(texts, [Some("الأول".into()), Some("الثاني".into()), None]);
        assert_eq!(db.nodes_without_text().unwrap(), [7]);
        // a backup carries it
        let kept = db.backup().unwrap();
        let mut other = UserDb::open_in_memory().unwrap();
        other.restore(&kept).unwrap();
        assert_eq!(other.backup().unwrap(), kept);
    }

    #[test]
    fn a_new_database_is_at_the_latest_version() {
        let db = UserDb::open_in_memory().unwrap();
        assert_eq!(db.version().unwrap(), latest_version());
    }

    #[test]
    fn comments_belong_to_a_category_and_a_node() {
        let db = UserDb::open_in_memory().unwrap();
        let cat = db.add_category(None, "فوائد").unwrap();
        db.add_comment(cat, 5, "حديث", "ملاحظة أولى", None).unwrap();
        db.add_comment(cat, 5, "", "ملاحظة ثانية", None).unwrap();
        db.add_comment(cat, 6, "", "أخرى", None).unwrap();
        assert_eq!(bodies(&db, 5), ["ملاحظة أولى", "ملاحظة ثانية"]);
        assert!(bodies(&db, 99).is_empty());
    }

    #[test]
    fn a_comment_needs_an_existing_category() {
        let db = UserDb::open_in_memory().unwrap();
        assert!(db.add_comment(42, 1, "", "x", None).is_err());
    }

    #[test]
    fn deleting_a_category_deletes_its_comments() {
        let db = UserDb::open_in_memory().unwrap();
        let cat = db.add_category(None, "c").unwrap();
        db.add_comment(cat, 1, "", "x", None).unwrap();
        db.conn
            .execute("DELETE FROM comment_category WHERE id = ?1", [cat])
            .unwrap();
        assert!(bodies(&db, 1).is_empty());
    }

    #[test]
    fn deleting_a_category_deletes_its_subcategories_and_their_comments() {
        let db = UserDb::open_in_memory().unwrap();
        let top = db.add_category(None, "top").unwrap();
        let sub = db.add_category(Some(top), "sub").unwrap();
        let other = db.add_category(None, "other").unwrap();
        db.add_comment(sub, 1, "", "in sub", None).unwrap();
        db.add_comment(other, 1, "", "kept", None).unwrap();
        assert!(db.delete_category(top).unwrap());
        let left: Vec<i64> = db.categories().unwrap().iter().map(|c| c.id).collect();
        assert_eq!(left, [other]);
        assert_eq!(bodies(&db, 1), ["kept"]);
    }

    #[test]
    fn a_comment_can_be_changed_and_deleted() {
        let db = UserDb::open_in_memory().unwrap();
        let cat = db.add_category(None, "c").unwrap();
        let id = db.add_comment(cat, 1, "a", "old", None).unwrap();
        assert!(db.update_comment(id, None, "b", "new").unwrap());
        assert_eq!(bodies(&db, 1), ["new"]);
        assert!(!db.update_comment(99, None, "", "").unwrap());
        assert!(db.delete_comment(id).unwrap());
        assert!(!db.delete_comment(id).unwrap());
        assert!(bodies(&db, 1).is_empty());
    }

    #[test]
    fn scopes_and_categories_can_be_deleted() {
        let db = UserDb::open_in_memory().unwrap();
        let s = db.add_scope("s", 0, "").unwrap();
        assert!(db.delete_scope(s).unwrap());
        assert!(!db.delete_scope(s).unwrap());
        let cat = db.add_category(None, "c").unwrap();
        db.add_comment(cat, 1, "", "x", None).unwrap();
        assert!(db.delete_category(cat).unwrap());
        assert!(bodies(&db, 1).is_empty());
    }

    #[test]
    fn settings_are_replaced_not_duplicated() {
        let db = UserDb::open_in_memory().unwrap();
        assert_eq!(db.setting("font").unwrap(), None);
        db.set_setting("font", "Amiri").unwrap();
        db.set_setting("font", "Noto").unwrap();
        assert_eq!(db.setting("font").unwrap().as_deref(), Some("Noto"));
    }

    #[test]
    fn scope_names_are_unique_and_sorted() {
        let db = UserDb::open_in_memory().unwrap();
        db.add_scope("ب", 0, "").unwrap();
        db.add_scope("أ", 1, "{}").unwrap();
        assert!(matches!(
            db.add_scope(" ب ", 0, ""),
            Err(UserDbError::NameTaken { kind: "scope", ref name }) if name == "ب"
        ));
        assert_eq!(db.scope_names().unwrap(), ["أ", "ب"]);
    }

    fn names(db: &UserDb) -> Vec<String> {
        db.categories()
            .unwrap()
            .into_iter()
            .map(|c| c.name)
            .collect()
    }

    fn taken(r: Result<impl std::fmt::Debug, UserDbError>) -> bool {
        matches!(
            r,
            Err(UserDbError::NameTaken {
                kind: "category",
                ..
            })
        )
    }

    #[test]
    fn a_category_name_already_used_is_refused_trimmed() {
        let db = UserDb::open_in_memory().unwrap();
        let first = db.add_category(None, "  تصنيف ").unwrap();
        assert_eq!(names(&db), ["تصنيف"], "stored trimmed");
        assert!(taken(db.add_category(None, "تصنيف")));
        assert!(taken(db.add_category(None, " تصنيف\t")));
        // under another parent too: the window lists every category in one list
        assert!(taken(db.add_category(Some(first), "تصنيف")));
        db.add_category(None, "تصنيف آخر").unwrap();
        assert_eq!(names(&db), ["تصنيف", "تصنيف آخر"]);
        let err = db.add_category(None, "تصنيف").unwrap_err().to_string();
        assert_eq!(err, "a category named «تصنيف» already exists");
    }

    #[test]
    fn a_category_renamed_to_another_name_in_use_is_refused_to_its_own_allowed() {
        let db = UserDb::open_in_memory().unwrap();
        let a = db.add_category(None, "أ").unwrap();
        let b = db.add_category(None, "ب").unwrap();
        assert!(taken(db.rename_category(b, " أ ")));
        assert!(db.rename_category(b, "ب").unwrap(), "its own name");
        assert!(
            db.rename_category(b, " ب ").unwrap(),
            "its own name, spaced"
        );
        assert!(db.rename_category(a, "ج").unwrap());
        assert_eq!(names(&db), ["ج", "ب"]);
        assert!(!db.rename_category(99, "د").unwrap(), "no such category");
        // a scope of that name is no category
        db.add_scope("س", 0, "").unwrap();
        assert!(db.rename_category(a, "س").unwrap());
    }

    #[test]
    fn categories_of_the_same_name_already_in_the_file_open_and_work() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("user.db");
        let (one, two) = {
            let db = UserDb::open(&path).unwrap();
            // written as an earlier version left them
            for _ in 0..2 {
                db.conn
                    .execute("INSERT INTO comment_category(name) VALUES ('مكرر')", [])
                    .unwrap();
            }
            let ids: Vec<i64> = db.categories().unwrap().iter().map(|c| c.id).collect();
            (ids[0], ids[1])
        };
        let db = UserDb::open(&path).unwrap();
        assert_eq!(names(&db), ["مكرر", "مكرر"]);
        db.add_comment(one, 1, "", "في الأول", None).unwrap();
        db.add_comment(two, 1, "", "في الثاني", None).unwrap();
        assert_eq!(bodies(&db, 1), ["في الأول", "في الثاني"]);
        // one keeps its name, the other can be renamed apart; a third of the name is refused
        assert!(db.rename_category(one, "مكرر").unwrap());
        assert!(taken(db.add_category(None, "مكرر")));
        assert!(db.rename_category(two, "مكرر ٢").unwrap());
        assert_eq!(names(&db), ["مكرر", "مكرر ٢"]);
        assert!(db.delete_category(one).unwrap());
        assert_eq!(bodies(&db, 1), ["في الثاني"]);
    }

    fn parent_of(db: &UserDb, id: i64) -> Option<i64> {
        db.categories()
            .unwrap()
            .into_iter()
            .find(|c| c.id == id)
            .unwrap()
            .parent_id
    }

    #[test]
    fn a_category_moves_under_another_and_back_to_the_top_with_what_it_holds() {
        let db = UserDb::open_in_memory().unwrap();
        let a = db.add_category(None, "أ").unwrap();
        let b = db.add_category(None, "ب").unwrap();
        let b1 = db.add_category(Some(b), "ب١").unwrap();
        db.add_comment(b1, 1, "", "في ب١", None).unwrap();
        assert!(db.move_category(b, Some(a)).unwrap());
        assert_eq!(parent_of(&db, b), Some(a));
        assert_eq!(parent_of(&db, b1), Some(b), "what it holds goes with it");
        assert_eq!(bodies(&db, 1), ["في ب١"]);
        assert!(db.move_category(b, None).unwrap());
        assert_eq!(parent_of(&db, b), None);
        // where it already is: allowed
        assert!(db.move_category(b1, Some(b)).unwrap());
        assert!(!db.move_category(99, None).unwrap(), "no such category");
        assert!(!db.move_category(99, Some(99)).unwrap(), "no such category");
        // a parent that does not exist is SQLite's constraint
        assert!(matches!(
            db.move_category(b, Some(99)),
            Err(UserDbError::Sqlite(_))
        ));
    }

    #[test]
    fn a_category_cannot_go_under_itself_or_one_it_holds() {
        let db = UserDb::open_in_memory().unwrap();
        let a = db.add_category(None, "أ").unwrap();
        let b = db.add_category(Some(a), "ب").unwrap();
        let c = db.add_category(Some(b), "ج").unwrap();
        let other = db.add_category(None, "د").unwrap();
        for (id, parent) in [(a, a), (a, b), (a, c), (b, c), (c, c)] {
            assert!(
                matches!(db.move_category(id, Some(parent)), Err(UserDbError::Cycle { id: i, parent: p }) if i == id && p == parent),
                "{id} under {parent}"
            );
        }
        assert_eq!(
            db.move_category(a, Some(c)).unwrap_err().to_string(),
            format!("category {a} cannot go under category {c}: it is that category or holds it")
        );
        // nothing moved
        assert_eq!(
            (parent_of(&db, a), parent_of(&db, b), parent_of(&db, c)),
            (None, Some(a), Some(b))
        );
        // a held category may go under another branch, or under one above it
        assert!(db.move_category(c, Some(other)).unwrap());
        assert!(db.move_category(c, Some(a)).unwrap());
    }

    #[test]
    fn a_cycle_already_in_a_file_does_not_hang_a_move() {
        let db = UserDb::open_in_memory().unwrap();
        let a = db.add_category(None, "أ").unwrap();
        let b = db.add_category(Some(a), "ب").unwrap();
        let other = db.add_category(None, "د").unwrap();
        db.conn
            .execute(
                "UPDATE comment_category SET parent_id = ?1 WHERE id = ?2",
                [b, a],
            )
            .unwrap();
        assert!(matches!(
            db.move_category(a, Some(b)),
            Err(UserDbError::Cycle { .. })
        ));
        assert!(db.move_category(a, Some(other)).unwrap());
        assert!(db.move_category(b, None).unwrap());
    }

    #[test]
    fn a_comment_moves_to_another_category() {
        let db = UserDb::open_in_memory().unwrap();
        let a = db.add_category(None, "أ").unwrap();
        let b = db.add_category(None, "ب").unwrap();
        let id = db.add_comment(a, 1, "ل", "نص", None).unwrap();
        assert!(db.update_comment(id, Some(b), "ل٢", "نص٢").unwrap());
        let c = &db.comments_of(1).unwrap()[0];
        assert_eq!(
            (c.category_id, c.label.as_str(), c.body.as_str()),
            (b, "ل٢", "نص٢")
        );
        // none given: it stays where it is
        assert!(db.update_comment(id, None, "ل", "نص").unwrap());
        assert_eq!(db.comments_of(1).unwrap()[0].category_id, b);
        // a category that does not exist is SQLite's constraint, and nothing changes
        assert!(db.update_comment(id, Some(99), "x", "y").is_err());
        assert_eq!(bodies(&db, 1), ["نص"]);
        // it goes with the category it is in when that is deleted
        assert!(db.delete_category(b).unwrap());
        assert!(bodies(&db, 1).is_empty());
    }

    #[test]
    fn a_scope_name_and_books_change_its_own_name_allowed() {
        let db = UserDb::open_in_memory().unwrap();
        let a = db.add_scope("أ", 0, r#"{"books":[1]}"#).unwrap();
        let b = db.add_scope("ب", 1, "<x/>").unwrap();
        assert!(db.update_scope(a, " ج ", 0, r#"{"books":[1,2]}"#).unwrap());
        assert!(matches!(
            db.update_scope(b, " ج", 0, ""),
            Err(UserDbError::NameTaken { kind: "scope", ref name }) if name == "ج"
        ));
        assert!(
            db.update_scope(b, " ب ", 0, r#"{"books":[3]}"#).unwrap(),
            "its own name"
        );
        assert!(!db.update_scope(99, "د", 0, "").unwrap(), "no such scope");
        // a category of that name is no scope
        db.add_category(None, "تصنيف").unwrap();
        assert!(db.update_scope(b, "تصنيف", 0, r#"{"books":[3]}"#).unwrap());
        let got: Vec<(String, i64, String)> = db
            .scopes()
            .unwrap()
            .into_iter()
            .map(|s| (s.name, s.book_kind, s.definition))
            .collect();
        assert_eq!(
            got,
            [
                ("ج".to_owned(), 0, r#"{"books":[1,2]}"#.to_owned()),
                ("تصنيف".to_owned(), 0, r#"{"books":[3]}"#.to_owned())
            ]
        );
    }

    #[test]
    fn a_scope_named_with_spaces_keeps_its_name_beside_the_trimmed_one() {
        let db = UserDb::open_in_memory().unwrap();
        db.add_scope("م", 0, "").unwrap();
        // as an import by an earlier version may have written it
        db.conn
            .execute(
                "INSERT INTO scope(name, book_kind, definition) VALUES (' م ', 0, '')",
                [],
            )
            .unwrap();
        let spaced = db.scopes().unwrap()[1].id;
        assert!(db.update_scope(spaced, "م", 0, r#"{"books":[1]}"#).unwrap());
        assert_eq!(db.scopes().unwrap()[1].name, " م ");
    }

    #[test]
    fn migration_down_and_up_again_works() {
        let mut db = UserDb::open_in_memory().unwrap();
        db.migrate_to(0).unwrap();
        assert_eq!(db.version().unwrap(), 0);
        let n: i64 = db
            .conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 0);
        db.migrate_to(latest_version()).unwrap();
        assert!(db.add_category(None, "x").is_ok());
    }

    #[test]
    fn a_version_beyond_the_latest_is_refused() {
        let mut db = UserDb::open_in_memory().unwrap();
        assert!(matches!(
            db.migrate_to(latest_version() + 1),
            Err(UserDbError::NoSuchVersion(_))
        ));
    }

    #[test]
    fn a_file_from_a_newer_app_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("user.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch("PRAGMA user_version = 99")
            .unwrap();
        assert!(matches!(
            UserDb::open(&path),
            Err(UserDbError::TooNew { found: 99, .. })
        ));
    }

    #[test]
    fn data_survives_reopening() {
        // user.db is a file of its own: a content update (which replaces content.db) never touches it
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.db");
        {
            let db = UserDb::open(&user).unwrap();
            let cat = db.add_category(None, "c").unwrap();
            db.add_comment(cat, 7, "", "kept", None).unwrap();
        }
        let db = UserDb::open(&user).unwrap();
        assert_eq!(bodies(&db, 7), ["kept"]);
    }
}
