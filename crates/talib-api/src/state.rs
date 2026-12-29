//! What the API serves from: content.db (a pool of read connections), the search index (opened in the background),
//! user.db (optional: the app runs without it and says why), the first-start build, and the loopback server.
//!
//! The state opens the content itself: at start when it is built (or given by [`Config`]), and when the first-start
//! build finishes; a client only polls `GET /v1/status`.
//!
//! Built data is checked against the sums its pack recorded ([`Integrity`]): at every start, in a thread of its own
//! once the content is open (nothing waits for it), and by the build itself. Data found damaged then (or by a read
//! that SQLite says is of a damaged file) is closed, marked not built and built again at once, by the first-start
//! build: once a run; damaged again, it is said, not built again.

use std::collections::{HashMap, VecDeque};
use std::ffi::OsString;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use rusqlite::Connection;
use serde::Serialize;
use talib_core::content::ContentDb;
use talib_core::data;
use talib_core::lists::CompoundTexts;
use talib_core::named_topics::{Offer, TopicIndex};
use talib_core::nodes::{TextRef, text_refs};
use talib_core::search::{
    Combine, Hit, Mark, SearchRequest, SearchResult, SearchService, SearchServiceError, TierCount,
};
use talib_core::tree_search::{Hits as TreeHits, TreeNames};
use talib_core::trees::Tree;
use talib_core::userdb::{Backup, UserDb, UserDbError};
use tokio::sync::watch;
use utoipa::ToSchema;

use crate::error::ApiError;
use crate::loopback::LoopbackServer;
use crate::routes::catalog::TreeSearchParams;
use crate::routes::trail::Call;

/// How many calls the trail of a problem report keeps (`GET /v1/trail`).
pub const TRAIL_LEN: usize = 100;

/// Where the content comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentSource {
    /// a content.db (and its search index) named by the environment: the E2E suites and development
    Given { db: PathBuf, index: Option<PathBuf> },
    /// the packed data shipped with the app (`talib-cli pack`'s output), built into `dir` at the first start. `free`,
    /// for the tests alone: a file whose number stands for the free bytes of the disk, read before each build
    Built {
        packed: PathBuf,
        dir: PathBuf,
        free: Option<PathBuf>,
    },
    /// no content: the user's data alone (`talib-cli` with no `--db`); the content's routes answer 503 `no_content`
    None,
}

/// Where the state's files are; the app's shell fills it at start ([`Config::resolve`]), nothing deeper reads the
/// environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub content: ContentSource,
    pub user_db: PathBuf,
}

impl Config {
    /// The places as the app has always read them: `TALIB_CONTENT_DB` (with `TALIB_INDEX_DIR`) names a content.db to
    /// open, else the packed data (`TALIB_PACKED`, else `<resources>/data`) is built into `TALIB_CONTENT_DIR` (else
    /// `<local_dir>/content`; `TALIB_FREE_FILE`, for the tests, gives the disk's free space); user.db is `TALIB_USER_DB`, else `<data_dir>/user.db`. An empty variable is unset.
    /// The two folders are one but on Windows, where `data_dir` is in the roaming profile, which a managed computer
    /// copies over the network, and `local_dir` is not: the built content, 1.4 GB made again at need, stays there.
    pub fn resolve(
        env: impl Fn(&str) -> Option<OsString>,
        data_dir: &Path,
        local_dir: &Path,
        resources: &Path,
    ) -> Self {
        let var = |name: &str| env(name).filter(|v| !v.is_empty()).map(PathBuf::from);
        let content = match var("TALIB_CONTENT_DB") {
            Some(db) => ContentSource::Given {
                db,
                index: var("TALIB_INDEX_DIR"),
            },
            None => ContentSource::Built {
                packed: var("TALIB_PACKED").unwrap_or_else(|| resources.join("data")),
                dir: var("TALIB_CONTENT_DIR").unwrap_or_else(|| local_dir.join("content")),
                free: var("TALIB_FREE_FILE"),
            },
        };
        Config {
            content,
            user_db: var("TALIB_USER_DB").unwrap_or_else(|| data_dir.join("user.db")),
        }
    }
}

/// A content.db that does not open: `damaged` when SQLite says the file is, else `content`.
fn content_error(e: talib_core::content::ContentError) -> ApiError {
    match e {
        talib_core::content::ContentError::Sqlite(e) => ApiError::from(e),
        e => ApiError::Content(e.to_string()),
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The message of a panic caught in a background thread.
pub(crate) fn panic_message(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<&str>()
        .map(ToString::to_string)
        .or_else(|| p.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

/// The read connections to content.db: one is opened at once (that checks the file), more as calls overlap, up to
/// [`Pool::MAX`]; each is kept for the next call. A lease waits on a condition variable: it is only ever taken on a
/// blocking thread ([`AppState::with_content`]).
pub(crate) struct Pool {
    path: PathBuf,
    /// The idle connections, and how many are open in all.
    idle: Mutex<(Vec<Connection>, usize)>,
    freed: Condvar,
    /// The labels of the trees searched so far, and the texts of المتون المجمعة once searched: read at the first
    /// search in each and kept as long as this content is open.
    names: Mutex<HashMap<Tree, Arc<TreeNames>>>,
    compound: Mutex<Option<Arc<CompoundTexts>>>,
}

impl Pool {
    pub(crate) const MAX: usize = 4;

    fn open(path: &Path) -> Result<Self, ApiError> {
        let first = Self::connect(path)?;
        Ok(Self {
            path: path.to_path_buf(),
            idle: Mutex::new((vec![first], 1)),
            freed: Condvar::new(),
            names: Mutex::default(),
            compound: Mutex::default(),
        })
    }

    /// The labels of a tree. The lock is held while they are read: letters typed meanwhile wait for the one read.
    fn names(&self, conn: &Connection, tree: Tree) -> Result<Arc<TreeNames>, ApiError> {
        let mut kept = lock(&self.names);
        if let Some(names) = kept.get(&tree) {
            return Ok(names.clone());
        }
        let names = Arc::new(TreeNames::read(conn, tree)?);
        kept.insert(tree, names.clone());
        Ok(names)
    }

    /// The texts of المتون المجمعة, as [`Pool::names`].
    fn compound(&self, conn: &Connection) -> Result<Arc<CompoundTexts>, ApiError> {
        let mut kept = lock(&self.compound);
        if let Some(texts) = &*kept {
            return Ok(texts.clone());
        }
        let texts = Arc::new(CompoundTexts::read(conn)?);
        *kept = Some(texts.clone());
        Ok(texts)
    }

    fn connect(path: &Path) -> Result<Connection, ApiError> {
        ContentDb::open(path)
            .map(ContentDb::into_connection)
            .map_err(content_error)
    }

    /// A connection for one call: an idle one, a new one, or the next one freed.
    fn lease(&self) -> Result<Lease<'_>, ApiError> {
        let mut g = lock(&self.idle);
        loop {
            if let Some(conn) = g.0.pop() {
                return Ok(Lease {
                    pool: self,
                    conn: Some(conn),
                });
            }
            if g.1 < Self::MAX {
                g.1 += 1;
                drop(g);
                return match Self::connect(&self.path) {
                    Ok(conn) => Ok(Lease {
                        pool: self,
                        conn: Some(conn),
                    }),
                    Err(e) => {
                        lock(&self.idle).1 -= 1;
                        self.freed.notify_one();
                        Err(e)
                    }
                };
            }
            g = self.freed.wait(g).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// (idle, open): every connection is back once no call runs.
    #[cfg(test)]
    fn counts(&self) -> (usize, usize) {
        let g = lock(&self.idle);
        (g.0.len(), g.1)
    }
}

/// A connection lent by the [`Pool`]; it goes back when dropped.
struct Lease<'a> {
    pool: &'a Pool,
    conn: Option<Connection>,
}

impl Lease<'_> {
    fn conn(&self) -> Result<&Connection, ApiError> {
        self.conn
            .as_ref()
            .ok_or_else(|| ApiError::Internal("a lease lost its connection".into()))
    }
}

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        if let Some(conn) = self.conn.take() {
            lock(&self.pool.idle).0.push(conn);
            self.pool.freed.notify_one();
        }
    }
}

/// The search index: opened in a background thread after the content (a cold start does not wait for it).
#[derive(Default)]
enum Search {
    #[default]
    Closed,
    Pending,
    Ready(Arc<Searcher>),
    Failed(String),
}

/// An open index and the ids of the last search, so the next pages of a list are read without searching again.
/// Searches run side by side (the service is `Sync`); only the cache has a lock, held for a lookup or a store.
struct Searcher {
    service: SearchService,
    /// the topics the words of a search name
    topics: TopicIndex,
    last: PageCache,
}

/// A criterion of a search that is a list of texts read from content.db, not words: a topic's texts, a narrator's
/// hadiths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Filter {
    /// the texts linked to a topic, and to the topics under it unless `only`
    Subject { id: i64, only: bool },
    /// the hadiths with a chain the narrator is in (his «الروايات»)
    Narrator(i64),
}

impl Filter {
    /// Its node ids, ascending.
    fn nodes(self, conn: &Connection) -> Result<Vec<i64>, ApiError> {
        Ok(match self {
            Filter::Subject { id, only: true } => talib_core::trees::subject_own_hits(conn, id)?,
            Filter::Subject { id, only: false } => talib_core::trees::subject_hits(conn, id)?,
            Filter::Narrator(id) => talib_core::narrators::chain_hadiths(conn, id)?,
        })
    }
}

/// What a search found depends on: the main request (its text may be empty), the extra criteria (each a request on
/// the same books) and the filters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SearchKey {
    pub(crate) main: SearchRequest,
    pub(crate) extra: Vec<SearchRequest>,
    /// what the hits do not have
    pub(crate) exclude: Vec<SearchRequest>,
    pub(crate) filters: Vec<Filter>,
}

impl SearchKey {
    /// The same search, its words (not those left out) without their vowel signs; `None` when none has any.
    fn without_signs(&self) -> Option<Self> {
        let bare = |r: &SearchRequest| r.without_signs();
        if bare(&self.main).is_none() && self.extra.iter().all(|r| bare(r).is_none()) {
            return None;
        }
        let of = |r: &SearchRequest| bare(r).unwrap_or_else(|| r.clone());
        Some(Self {
            main: of(&self.main),
            extra: self.extra.iter().map(of).collect(),
            ..self.clone()
        })
    }
}

/// What was found so far (`None`: nothing asked yet), only the `keep` of one more criterion (ascending ids) kept.
fn narrowed(found: Option<SearchResult>, keep: Vec<i64>) -> SearchResult {
    let Some(mut found) = found else {
        return SearchResult::unranked(keep);
    };
    found.retain(|id| keep.binary_search(&id).is_ok());
    found
}

/// What a search finds, its words to leave out aside: every criterion holds for each hit ([`AppState::search`]).
fn matched(
    service: &SearchService,
    conn: &Connection,
    key: &SearchKey,
) -> Result<SearchResult, ApiError> {
    let SearchKey {
        main,
        extra,
        filters,
        ..
    } = key;
    let failed = |e: SearchServiceError| ApiError::Search(e.to_string());
    let mut all: Option<SearchResult> = None;
    if !main.text.trim().is_empty() {
        all = Some(service.find_in(conn, main).map_err(failed)?);
    }
    for r in extra {
        let keep = service.matching_in(conn, r).map_err(failed)?;
        all = Some(narrowed(all, keep));
    }
    for f in filters {
        if all.as_ref().is_some_and(|a| a.ids.is_empty()) {
            break;
        }
        let keep = service.searchable(&f.nodes(conn)?, main.book_ids.as_deref());
        all = Some(narrowed(all, keep));
    }
    all.ok_or_else(|| ApiError::BadRequest("a search needs words, a topic or a narrator".into()))
}

/// The same search without what opens its words and names nothing («حديث عن»), when they are in no text with it, nor
/// without their vowel signs. Only the phrase is looked for: a nearest search would read every text with «عن».
fn without_lead(
    service: &SearchService,
    conn: &Connection,
    key: &SearchKey,
) -> Result<Option<SearchKey>, ApiError> {
    let Some(rest) = key.main.without_lead() else {
        return Ok(None);
    };
    let whole = SearchRequest {
        combine: Combine::Phrase,
        ..key.main.clone()
    };
    for phrase in [whole.without_signs(), Some(whole)].into_iter().flatten() {
        let texts = service.matching_in(conn, &phrase);
        if !texts
            .map_err(|e| ApiError::Search(e.to_string()))?
            .is_empty()
        {
            return Ok(None);
        }
    }
    let shorter = SearchKey {
        main: rest,
        ..key.clone()
    };
    // «صحة حديث» before «معنى الحياء»: what is searched has no lead of its own, so that asked again it is the same
    Ok(Some(
        without_lead(service, conn, &shorter)?.unwrap_or(shorter),
    ))
}

/// Takes from what was found the texts with the words to leave out.
fn leave_out(
    service: &SearchService,
    conn: &Connection,
    exclude: &[SearchRequest],
    found: &mut SearchResult,
) -> Result<(), ApiError> {
    let failed = |e: SearchServiceError| ApiError::Search(e.to_string());
    for r in exclude {
        if found.ids.is_empty() {
            break;
        }
        let mut out = service.excluded_in(conn, r).map_err(failed)?;
        // as what is searched: in no text with its vowel signs, it is left out without them
        if out.is_empty()
            && let Some(bare) = r.without_signs()
        {
            out = service.excluded_in(conn, &bare).map_err(failed)?;
            found.unsigned.push(r.text.clone());
        }
        found.retain(|id| out.binary_search(&id).is_err());
    }
    Ok(())
}

/// A page of a search, and how many hits it has in all and in each tier.
pub(crate) struct Found {
    pub(crate) total: usize,
    pub(crate) books: usize,
    pub(crate) tiers: Vec<TierCount>,
    pub(crate) unsigned: Vec<String>,
    pub(crate) searched: Option<String>,
    pub(crate) hits: Vec<Hit>,
    pub(crate) topics: Vec<Offer>,
}

/// What a search is asked beside its hits: the topics its words name.
pub(crate) struct TopicsOf {
    /// the words alone were asked, with nothing else: they may name a topic
    pub(crate) named: bool,
    /// they are more than one word: when they are in no text, the topics near them
    pub(crate) near: bool,
}

/// Opens the index and reads the topics at the same time, each with a connection of its own.
fn open_search(
    db: &ContentDb,
    path: &Path,
    dir: &Path,
) -> Result<(SearchService, TopicIndex), String> {
    std::thread::scope(|s| {
        let topics = s.spawn(|| {
            let own = ContentDb::open(path).map_err(|e| e.to_string())?;
            TopicIndex::read(own.connection()).map_err(|e| e.to_string())
        });
        let service = SearchService::open(db.connection(), dir).map_err(|e| e.to_string());
        let topics = topics
            .join()
            .unwrap_or_else(|p| Err(panic_message(&*p).to_owned()));
        Ok((service?, topics?))
    })
}

/// The topics offered over the hits of a search of `words`, but those it already asks: those its words name, else, when they are
/// in no text, those near them.
fn offered(
    searcher: &Searcher,
    key: &SearchKey,
    words: &str,
    of: &TopicsOf,
    absent: bool,
) -> Vec<Offer> {
    let books = key.main.book_ids.as_deref();
    let count = |texts: &[i64]| searcher.service.searchable(texts, books).len();
    let mut offers = Vec::new();
    if of.named {
        offers = searcher.topics.named(words, count);
    }
    if offers.is_empty() && of.near && absent {
        offers = searcher.topics.near(words, count);
    }
    offers.retain(|o| {
        !key.filters
            .iter()
            .any(|f| matches!(f, Filter::Subject { id, .. } if *id == o.id))
    });
    offers
}

/// What the last search asked found (its criteria, without the page).
#[derive(Default)]
pub(crate) struct PageCache(Mutex<Option<(SearchKey, Arc<SearchResult>)>>);

impl PageCache {
    /// What `key` finds: the stored answer when it is the last search, else `find`'s (then stored).
    pub(crate) fn found(
        &self,
        key: SearchKey,
        find: impl FnOnce() -> Result<SearchResult, ApiError>,
    ) -> Result<Arc<SearchResult>, ApiError> {
        if let Some((k, found)) = &*lock(&self.0)
            && *k == key
        {
            return Ok(found.clone());
        }
        let found = Arc::new(find()?);
        *lock(&self.0) = Some((key, found.clone()));
        Ok(found)
    }
}

/// Where the first-start build is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum SetupState {
    /// not started
    #[default]
    Idle,
    /// running: `step`, `done` and `total` say how far
    Building,
    /// built and opened
    Done,
    /// failed: `error` says why
    Error,
}

/// The first-start build.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, ToSchema)]
pub struct Setup {
    pub state: SetupState,
    /// whether the packed data still has to be built (nothing built, or another version built); false when the
    /// content is given by the environment
    pub needed: bool,
    /// the step being run
    pub step: Option<data::Step>,
    /// done so far, in the step's unit
    pub done: u64,
    /// the step's whole
    pub total: u64,
    /// why the build failed
    pub error: Option<String>,
    /// the build did not begin because the disk has no room for it: how much it needs and how much there is
    pub room: Option<Room>,
}

/// The room the build needs on the disk of the content's folder, and does not have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct Room {
    /// the free bytes needed: the content built, a margin, less what of an earlier content is removed first
    pub needed: u64,
    /// the free bytes there are
    pub free: u64,
}

/// Where the check of the built data against its pack's sums is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum IntegrityState {
    /// the built files are being hashed, in the background (the app is in use meanwhile)
    Checking,
    /// they match the sums the pack recorded, at `checked_at` (by this check, or by the build that made them)
    Ok,
    /// they differ, or a read found content.db damaged, and could not be built again (the setup says why)
    Mismatch,
    /// found damaged: closed, and built again by the setup's build (its progress in `setup`)
    Rebuilding,
    /// damaged again after this run's rebuild, or built again and still not matching: not built again in this run
    Unverifiable,
}

/// The check of the built data (absent when there is none: the content given by the environment, no content, nothing
/// built yet, or packed data of an earlier pack that records no sums).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Integrity {
    pub state: IntegrityState,
    /// sha256 of the upstream content.db the data was made from (data/SOURCE.md)
    pub source_sha256: String,
    /// when the built files were last found matching (UTC, `YYYY-MM-DDTHH:MM:SSZ`)
    pub checked_at: Option<String>,
    /// what was found to differ or to fail
    pub error: Option<String>,
}

/// The check, and whether this run already built the data again.
#[derive(Default)]
struct Check {
    shown: Option<Integrity>,
    rebuilt: bool,
}

/// Writes a file whole or not at all: beside its place first, then into it, so that a full disk leaves what was there.
///
/// # Errors
/// What writing it gives.
pub fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let written = std::fs::File::create(&part)
        .and_then(|mut f| {
            std::io::Write::write_all(&mut f, bytes)?;
            f.sync_all()
        })
        .and_then(|()| std::fs::rename(&part, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    written
}

/// Now, in UTC, as `YYYY-MM-DDTHH:MM:SSZ` (user.db's form).
fn now_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    utc(secs)
}

/// Seconds since 1970 as `YYYY-MM-DDTHH:MM:SSZ` (days to a civil date: Howard Hinnant's algorithm).
fn utc(secs: u64) -> String {
    let (days, rest) = (secs / 86_400, secs % 86_400);
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

/// What is open, as `GET /v1/status` reports it (with the setup).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    pub content: bool,
    pub search: bool,
    pub search_pending: bool,
    pub search_error: Option<String>,
    pub user: bool,
    pub user_error: Option<String>,
    pub user_newer: bool,
}

struct Inner {
    config: Config,
    content: Mutex<Option<Arc<Pool>>>,
    search: Mutex<Search>,
    user: Mutex<Option<UserDb>>,
    /// Why user.db could not be opened at start (the app runs without it).
    user_error: Mutex<Option<String>>,
    /// That was because a newer version of the app wrote it.
    user_newer: AtomicBool,
    setup: Mutex<Setup>,
    integrity: Mutex<Check>,
    /// Counts the openings and closings of the content: an index opened for content since closed is not kept.
    generation: AtomicU64,
    loopback: LoopbackServer,
    /// Fires whenever what [`AppState::opened`] or [`AppState::setup`] report changes.
    changed: watch::Sender<()>,
    /// The last content calls, the oldest first, at most [`TRAIL_LEN`] (`GET /v1/trail`).
    trail: Mutex<VecDeque<Call>>,
}

/// The API's state, shared by every request (cheap to clone).
#[derive(Clone)]
pub struct AppState(Arc<Inner>);

impl AppState {
    /// Opens what `config` names, blocking for a moment (the shell calls it at start, off its event loop): user.db
    /// (a failure is kept for the status; the app runs without it) and the content when it is given or built (its
    /// index then opens in the background). Built data that no longer opens is marked not built: the setup is needed
    /// again.
    #[must_use]
    pub fn open(config: Config) -> Self {
        let state = AppState(Arc::new(Inner {
            config,
            content: Mutex::new(None),
            search: Mutex::new(Search::Closed),
            user: Mutex::new(None),
            user_error: Mutex::new(None),
            user_newer: AtomicBool::new(false),
            setup: Mutex::new(Setup::default()),
            integrity: Mutex::new(Check::default()),
            generation: AtomicU64::new(0),
            loopback: LoopbackServer::default(),
            changed: watch::Sender::new(()),
            trail: Mutex::new(VecDeque::with_capacity(TRAIL_LEN)),
        }));
        state.open_user();
        match state.0.config.content.clone() {
            ContentSource::Given { db, index } => {
                if let Err(e) = state.open_content(&db, index.as_deref()) {
                    eprintln!("{}: {e}", db.display());
                }
            }
            ContentSource::Built { packed, dir, .. } if data::is_built(&packed, &dir) => {
                match state.open_content(
                    &dir.join(data::CONTENT_DB),
                    Some(&dir.join(data::INDEX_DIR)),
                ) {
                    Ok(()) => state.start_check(&packed, dir),
                    Err(e) => {
                        // damaged since it was built: not built any more, so the setup builds it again
                        eprintln!("the built data does not open, it will be built again: {e}");
                        if let Err(u) = data::unbuild(&dir) {
                            eprintln!("{u}");
                        }
                    }
                }
            }
            ContentSource::Built { .. } | ContentSource::None => {}
        }
        state
    }

    fn open_user(&self) {
        let path = &self.0.config.user_db;
        match UserDb::open(path) {
            Ok(db) => {
                *lock(&self.0.user) = Some(db);
                *lock(&self.0.user_error) = None;
            }
            Err(e) => {
                self.0
                    .user_newer
                    .store(matches!(e, UserDbError::TooNew { .. }), Ordering::SeqCst);
                let why = format!("{}: {e}", path.display());
                eprintln!("{why}");
                *lock(&self.0.user_error) = Some(why);
            }
        }
    }

    /// Opens content.db; with an index folder, the index opens in a background thread: the content is usable at
    /// once, the status says `search_pending` until the index is ready (or `search_error`).
    fn open_content(&self, path: &Path, index_dir: Option<&Path>) -> Result<(), ApiError> {
        let pool = Pool::open(path)?;
        let index = match index_dir {
            Some(dir) => Some((
                ContentDb::open(path).map_err(content_error)?,
                dir.to_path_buf(),
            )),
            None => None,
        };
        let generation = self.0.generation.fetch_add(1, Ordering::SeqCst) + 1;
        *lock(&self.0.content) = Some(Arc::new(pool));
        *lock(&self.0.search) = if index.is_some() {
            Search::Pending
        } else {
            Search::Closed
        };
        self.changed();
        self.fill_comments_now();
        if let Some((db, dir)) = index {
            let state = self.clone();
            let path = path.to_path_buf();
            std::thread::spawn(move || {
                let opened = catch_unwind(AssertUnwindSafe(|| open_search(&db, &path, &dir)));
                drop(db);
                let mut search = lock(&state.0.search);
                // the content was closed (found damaged) or opened again while the index opened: not this index's
                if state.0.generation.load(Ordering::SeqCst) != generation {
                    return;
                }
                *search = match opened {
                    Ok(Ok((service, topics))) => Search::Ready(Arc::new(Searcher {
                        service,
                        topics,
                        last: PageCache::default(),
                    })),
                    Ok(Err(e)) => Search::Failed(e.to_string()),
                    Err(p) => Search::Failed(format!(
                        "the search index could not be opened: {}",
                        panic_message(&*p)
                    )),
                };
                drop(search);
                state.changed();
            });
        }
        Ok(())
    }

    /// Closes content.db and its index (the calls running keep their connection to the end): the next calls answer
    /// 503 `no_content` until the content opens again.
    fn close_content(&self) {
        self.0.generation.fetch_add(1, Ordering::SeqCst);
        *lock(&self.0.content) = None;
        *lock(&self.0.search) = Search::Closed;
        self.changed();
    }

    /// Starts checking the built data in `dir` against the sums its manifest records, in a thread of its own (a
    /// file read whole, never a connection of the pool): nothing waits for it. A manifest of an earlier pack records
    /// none: no check.
    fn start_check(&self, packed: &Path, dir: PathBuf) {
        let Ok(manifest) = data::read_manifest(packed) else {
            return;
        };
        // on a phone (data::ARCHIVE) the build's own check is the one there is, and what SQLite finds as it reads: 1.4 GB
        // read at every start take a phone's battery, and its flash seconds in which the first screens wait
        if manifest.built.is_none() || data::is_archive(packed) {
            return;
        }
        lock(&self.0.integrity).shown = Some(Integrity {
            state: IntegrityState::Checking,
            source_sha256: manifest.content.source_sha256,
            checked_at: None,
            error: None,
        });
        self.changed();
        let state = self.clone();
        let spawned = std::thread::Builder::new()
            .name("talib-verify".into())
            .spawn(move || {
                let verdict = catch_unwind(AssertUnwindSafe(|| data::verify(&dir)));
                match verdict {
                    Ok(Ok(data::Verdict::Matches)) => {
                        let mut c = lock(&state.0.integrity);
                        // a read may have found it damaged meanwhile: that stands
                        if let Some(i) = c.shown.as_mut()
                            && i.state == IntegrityState::Checking
                        {
                            i.state = IntegrityState::Ok;
                            i.checked_at = Some(now_utc());
                        }
                    }
                    Ok(Ok(data::Verdict::Unrecorded)) => lock(&state.0.integrity).shown = None,
                    Ok(Ok(data::Verdict::Differs(names))) => {
                        state.damaged(format!(
                            "these built files differ from their record: {}",
                            names.join(", ")
                        ));
                    }
                    Ok(Err(e)) => {
                        state.damaged(format!("the built data could not be checked: {e}"))
                    }
                    Err(p) => state.damaged(format!("the check stopped: {}", panic_message(&*p))),
                }
                state.changed();
            });
        if let Err(e) = spawned {
            eprintln!("the check of the built data could not start: {e}");
            lock(&self.0.integrity).shown = None;
        }
    }

    /// The built data is damaged (its sums differ, or a read failed on a damaged file): closed, marked not built and
    /// built again at once by the setup's build, the first time in this run; the next time it is only said
    /// (`unverifiable`). Nothing for content given by the environment.
    pub(crate) fn damaged(&self, why: String) {
        let ContentSource::Built { packed, dir, .. } = &self.0.config.content else {
            return;
        };
        {
            let mut c = lock(&self.0.integrity);
            let state = c.shown.as_ref().map(|i| i.state);
            if matches!(
                state,
                Some(IntegrityState::Rebuilding | IntegrityState::Unverifiable)
            ) {
                return;
            }
            let source_sha256 = match &c.shown {
                Some(i) => i.source_sha256.clone(),
                None => data::read_manifest(packed)
                    .map(|m| m.content.source_sha256)
                    .unwrap_or_default(),
            };
            let checked_at = c.shown.as_ref().and_then(|i| i.checked_at.clone());
            let again = c.rebuilt;
            c.rebuilt = true;
            c.shown = Some(Integrity {
                state: if again {
                    IntegrityState::Unverifiable
                } else {
                    IntegrityState::Rebuilding
                },
                source_sha256,
                checked_at,
                error: Some(why.clone()),
            });
            if again {
                eprintln!(
                    "the built data is damaged again, it is not built again in this run: {why}"
                );
                drop(c);
                self.changed();
                return;
            }
        }
        eprintln!("the built data is damaged, it is built again: {why}");
        self.close_content();
        if let Err(e) = data::unbuild(dir) {
            eprintln!("{e}");
        }
        if let Err(e) = self.start_setup() {
            if let Some(i) = lock(&self.0.integrity).shown.as_mut() {
                i.state = IntegrityState::Mismatch;
                i.error = Some(e.to_string());
            }
            self.changed();
        }
    }

    /// After a build: data built and opened matches its record (the build compared every file), unless the manifest
    /// records none; a build that differed from the record is `unverifiable`; a rebuild that failed otherwise leaves
    /// the data damaged and not built (`mismatch`, the setup says why).
    fn after_build(&self, outcome: &Result<(), (String, bool)>) {
        let ContentSource::Built { packed, .. } = &self.0.config.content else {
            return;
        };
        let manifest = data::read_manifest(packed).ok();
        let mut c = lock(&self.0.integrity);
        let source_sha256 = manifest
            .as_ref()
            .map(|m| m.content.source_sha256.clone())
            .unwrap_or_default();
        match outcome {
            Ok(()) => {
                c.shown = manifest.filter(|m| m.built.is_some()).map(|_| Integrity {
                    state: IntegrityState::Ok,
                    source_sha256,
                    checked_at: Some(now_utc()),
                    error: None,
                });
            }
            Err((why, true)) => {
                c.rebuilt = true;
                c.shown = Some(Integrity {
                    state: IntegrityState::Unverifiable,
                    source_sha256,
                    checked_at: None,
                    error: Some(why.clone()),
                });
            }
            Err((why, false)) => {
                if let Some(i) = c.shown.as_mut()
                    && i.state == IntegrityState::Rebuilding
                {
                    i.state = IntegrityState::Mismatch;
                    i.error = Some(why.clone());
                }
            }
        }
    }

    /// Keeps `call` as the trail's last, dropping its oldest beyond [`TRAIL_LEN`].
    pub(crate) fn record(&self, call: Call) {
        let mut t = lock(&self.0.trail);
        if t.len() == TRAIL_LEN {
            t.pop_front();
        }
        t.push_back(call);
    }

    /// The trail's calls, the oldest first.
    pub(crate) fn trail(&self) -> Vec<Call> {
        lock(&self.0.trail).iter().cloned().collect()
    }

    /// The check of the built data, when there is one.
    #[must_use]
    pub fn integrity(&self) -> Option<Integrity> {
        lock(&self.0.integrity).shown.clone()
    }

    /// A call's result: a failure that says content.db is damaged starts its rebuild ([`AppState::damaged`]).
    fn noticed<T>(&self, r: Result<T, ApiError>) -> Result<T, ApiError> {
        if let Err(e) = &r
            && e.is_damage()
        {
            self.damaged(e.to_string());
        }
        r
    }

    fn changed(&self) {
        self.0.changed.send_replace(());
    }

    /// A receiver that wakes whenever the status changes (the index opened, the build moved on).
    #[must_use]
    pub fn watch(&self) -> watch::Receiver<()> {
        self.0.changed.subscribe()
    }

    /// What is open, and why the index or user.db is not.
    #[must_use]
    pub fn opened(&self) -> Opened {
        let (search, search_pending, search_error) = match &*lock(&self.0.search) {
            Search::Closed => (false, false, None),
            Search::Pending => (false, true, None),
            Search::Ready(_) => (true, false, None),
            Search::Failed(e) => (false, false, Some(e.clone())),
        };
        Opened {
            content: lock(&self.0.content).is_some(),
            search,
            search_pending,
            search_error,
            user: lock(&self.0.user).is_some(),
            user_error: lock(&self.0.user_error).clone(),
            user_newer: self.0.user_newer.load(Ordering::SeqCst),
        }
    }

    /// The first-start build, and whether it is needed.
    #[must_use]
    pub fn setup(&self) -> Setup {
        let mut s = lock(&self.0.setup).clone();
        s.needed = match &self.0.config.content {
            ContentSource::Given { .. } | ContentSource::None => false,
            ContentSource::Built { packed, dir, .. } => !data::is_built(packed, dir),
        };
        s
    }

    /// Starts building the packed data in a background thread; the status tells how far, and the content opens
    /// when it is built. A second start while it runs joins it. user.db is never touched.
    ///
    /// # Errors
    /// [`ApiError::Setup`] when the content is given (nothing to build) or the packed data is missing.
    pub fn start_setup(&self) -> Result<(), ApiError> {
        let ContentSource::Built { packed, dir, free } = self.0.config.content.clone() else {
            return Err(ApiError::Setup(
                "nothing to build: content.db is given (TALIB_CONTENT_DB)".into(),
            ));
        };
        if !data::is_there(&packed) {
            return Err(ApiError::Setup(format!(
                "the packed data is missing: {}",
                packed.display()
            )));
        }
        {
            let mut s = lock(&self.0.setup);
            // a second start (the window reloaded while building) joins the running build
            if s.state == SetupState::Building {
                return Ok(());
            }
            *s = Setup {
                state: SetupState::Building,
                ..Setup::default()
            };
        }
        self.changed();
        let state = self.clone();
        std::thread::spawn(move || {
            // a panic ends the build as an error: the window would otherwise wait for it forever
            let mut room = None;
            let built = catch_unwind(AssertUnwindSafe(|| {
                // before anything is written: a build that cannot end would be stopped halfway by the full disk
                let free = free
                    .and_then(|f| std::fs::read_to_string(f).ok())
                    .and_then(|n| n.trim().parse().ok());
                data::check_room(&packed, &dir, free)?;
                data::build(&packed, &dir, |p| {
                    {
                        let mut s = lock(&state.0.setup);
                        s.step = Some(p.step);
                        s.done = p.done;
                        s.total = p.total;
                    }
                    state.changed();
                })
            }));
            let outcome: Result<(), (String, bool)> = match built {
                Ok(Ok(())) => state
                    .open_content(
                        &dir.join(data::CONTENT_DB),
                        Some(&dir.join(data::INDEX_DIR)),
                    )
                    .map_err(|e| (format!("the built data does not open: {e}"), false)),
                Ok(Err(e)) => {
                    let mismatch = matches!(e, data::DataError::Mismatch(_));
                    if let data::DataError::NoRoom { needed, free } = e {
                        room = Some(Room { needed, free });
                    }
                    Err((e.to_string(), mismatch))
                }
                Err(p) => Err((format!("the build stopped: {}", panic_message(&*p)), false)),
            };
            state.after_build(&outcome);
            // the archive a phone fetched (data::ARCHIVE) is of no more use, or is not the one published: it is fetched
            // again then. A build that had not the room, say, finds it there when it is tried again
            if data::is_archive(&packed)
                && (outcome.is_ok() || !data::is_whole(&packed))
                && let Err(e) = std::fs::remove_file(&packed)
            {
                eprintln!("{}: {e}", packed.display());
            }
            {
                let mut s = lock(&state.0.setup);
                match outcome {
                    Ok(()) => s.state = SetupState::Done,
                    Err((e, _)) => {
                        s.state = SetupState::Error;
                        s.error = Some(e);
                        s.room = room;
                    }
                }
            }
            state.changed();
        });
        Ok(())
    }

    /// Runs `f` on a read connection to content.db, on a blocking thread (rusqlite is synchronous, and waiting for a
    /// free connection blocks).
    ///
    /// # Errors
    /// [`ApiError::NoContent`] before content.db is open; what `f` returns.
    pub async fn with_content<T, F>(&self, f: F) -> Result<T, ApiError>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> Result<T, ApiError> + Send + 'static,
    {
        let pool = lock(&self.0.content).clone().ok_or(ApiError::NoContent)?;
        let r = blocking(move || {
            let lease = pool.lease()?;
            f(lease.conn()?)
        })
        .await;
        self.noticed(r)
    }

    /// The items of a tree whose label holds what is typed ([`TreeNames::find`]), or is that word ([`TreeNames::word`]).
    ///
    /// # Errors
    /// As [`AppState::with_content`].
    pub(crate) async fn tree_search(
        &self,
        tree: Tree,
        q: TreeSearchParams,
    ) -> Result<TreeHits, ApiError> {
        let pool = lock(&self.0.content).clone().ok_or(ApiError::NoContent)?;
        self.with_content(move |conn| {
            let names = pool.names(conn, tree)?;
            Ok(if q.word {
                names.word(conn, &q.q, q.limit)?
            } else {
                names.find(conn, &q.q, q.offset, q.limit)?
            })
        })
        .await
    }

    /// The hadiths of المتون المجمعة whose text holds what is typed ([`CompoundTexts::find`]).
    ///
    /// # Errors
    /// As [`AppState::with_content`].
    pub(crate) async fn compound_search(&self, typed: String) -> Result<Vec<i64>, ApiError> {
        let pool = lock(&self.0.content).clone().ok_or(ApiError::NoContent)?;
        self.with_content(move |conn| Ok(pool.compound(conn)?.find(&typed)))
            .await
    }

    /// Runs `f` on user.db on a blocking thread.
    ///
    /// # Errors
    /// [`ApiError::UserClosed`] when user.db is not open (with why it could not be), [`ApiError::UserNewer`] when that is
    /// because a newer version of the app wrote it; what `f` returns.
    pub async fn with_user<T, F>(&self, f: F) -> Result<T, ApiError>
    where
        T: Send + 'static,
        F: FnOnce(&mut UserDb) -> Result<T, ApiError> + Send + 'static,
    {
        let me = self.clone();
        blocking(move || match &mut *lock(&me.0.user) {
            Some(u) => f(u),
            None => {
                let why = match &*lock(&me.0.user_error) {
                    Some(why) => format!("no user.db is open: {why}"),
                    None => "no user.db is open".to_owned(),
                };
                Err(if me.0.user_newer.load(Ordering::SeqCst) {
                    ApiError::UserNewer(why)
                } else {
                    ApiError::UserClosed(why)
                })
            }
        })
        .await
    }

    /// What tells a text without its id, to keep with a comment on it: none where content.db is not open or has no such
    /// text (the comment is saved all the same, and gets it when the content opens).
    pub(crate) async fn text_ref(&self, node: i64) -> Option<TextRef> {
        self.with_content(move |conn| Ok(text_refs(conn, &[node])?.pop()))
            .await
            .ok()
            .flatten()
            .map(|(_, text)| text)
    }

    /// [`AppState::fill_comments_now`], from a request.
    pub(crate) async fn fill_comments(&self) {
        let me = self.clone();
        let filled = blocking(move || {
            me.fill_comments_now();
            Ok(())
        });
        if let Err(e) = filled.await {
            eprintln!("{e}");
        }
    }

    /// Gives the comments that lack it what tells their text (those of a version up to 0.8.3, once): one on a text
    /// content.db does not have stays as it is. A failure is only written down: the comments are whole without it, and it
    /// is tried again when the content opens again.
    fn fill_comments_now(&self) {
        let filled = (|| {
            let nodes = match &*lock(&self.0.user) {
                Some(u) => u.nodes_without_text()?,
                None => return Ok(()),
            };
            if nodes.is_empty() {
                return Ok(());
            }
            let Some(pool) = lock(&self.0.content).clone() else {
                return Ok(());
            };
            let texts = text_refs(pool.lease()?.conn()?, &nodes)?;
            if let Some(u) = &mut *lock(&self.0.user) {
                u.fill_texts(&texts)?;
            }
            Ok::<_, ApiError>(())
        })();
        if let Err(e) = filled {
            eprintln!("the comments' texts were not written with them: {e}");
        }
    }

    /// Writes a backup in the folder `backups` beside user.db, named by the time; returns the file.
    ///
    /// # Errors
    /// [`ApiError::Internal`] when it cannot be written.
    pub(crate) async fn keep_backup(&self, backup: Backup) -> Result<PathBuf, ApiError> {
        let dir = self.0.config.user_db.with_file_name("backups");
        blocking(move || {
            let written = (|| {
                std::fs::create_dir_all(&dir)?;
                let stem = format!("before-restore-{}", now_utc().replace(':', "-"));
                // two in one second: the second beside the first
                let path = (1..)
                    .map(|n| match n {
                        1 => dir.join(format!("{stem}.json")),
                        n => dir.join(format!("{stem}-{n}.json")),
                    })
                    .find(|p| !p.exists())
                    .unwrap_or_else(|| dir.join(&stem));
                write_whole(&path, &serde_json::to_vec(&backup)?)?;
                Ok(path)
            })();
            written
                .map_err(|e: std::io::Error| ApiError::Internal(format!("{}: {e}", dir.display())))
        })
        .await
    }

    /// A search: the total, and the hits from `offset` (at most `limit`). The ids found are kept for the next pages:
    /// the same search again with another `offset` does not search again. Every criterion holds for each hit: the
    /// main request's words (none when its text is empty), each extra request's, each filter (its texts, as the
    /// index could find them: leaf hadith paragraphs of the books asked). A service book asked for is searched in its
    /// own texts ([`SearchService::find_in`]).
    ///
    /// # Errors
    /// [`ApiError::BadRequest`] for a search with no criterion at all.
    pub(crate) async fn search(
        &self,
        key: SearchKey,
        offset: usize,
        limit: usize,
        topics: Option<TopicsOf>,
    ) -> Result<Found, ApiError> {
        let searcher = match &*lock(&self.0.search) {
            Search::Ready(s) => s.clone(),
            _ => return Err(ApiError::NoSearch),
        };
        let pool = lock(&self.0.content).clone().ok_or(ApiError::NoContent)?;
        let r = blocking(move || {
            let lease = pool.lease()?;
            let conn = lease.conn()?;
            let found = searcher.last.found(key.clone(), || {
                let service = &searcher.service;
                let shorter = without_lead(service, conn, &key)?;
                let key = shorter.as_ref().unwrap_or(&key);
                let mut found = matched(service, conn, key)?;
                // words typed with their vowel signs and in no text with them: the same words without
                if found.is_absent()
                    && let Some(bare) = key.without_signs()
                {
                    found = matched(service, conn, &bare)?;
                    let asked = std::iter::once(&key.main).chain(&key.extra);
                    let searched = std::iter::once(&bare.main).chain(&bare.extra);
                    let dropped = asked.zip(searched).filter(|(a, b)| a.text != b.text);
                    found.unsigned = dropped.map(|(a, _)| a.text.clone()).collect();
                }
                leave_out(service, conn, &key.exclude, &mut found)?;
                found.searched = shorter.as_ref().map(|k| k.main.text.clone());
                Ok(found)
            })?;
            let page: Vec<i64> = found.ids.iter().skip(offset).take(limit).copied().collect();
            let hits = talib_core::search::hits(conn, &page)
                .map_err(|e| ApiError::Search(e.to_string()))?;
            let topics = topics.map_or_else(Vec::new, |of| {
                let words = found.searched.as_deref().unwrap_or(&key.main.text);
                offered(&searcher, &key, words, &of, found.is_absent())
            });
            Ok(Found {
                topics,
                total: found.ids.len(),
                books: searcher.service.books_in(key.main.book_ids.as_deref()),
                tiers: found.tiers.clone(),
                unsigned: found.unsigned.clone(),
                searched: found.searched.clone(),
                hits,
            })
        })
        .await;
        self.noticed(r)
    }

    /// The words of some texts that a search's criteria of words matched ([`SearchService::marks`]), in the order of
    /// `nodes`; a node that is not there is left out.
    ///
    /// # Errors
    /// [`ApiError::NoSearch`] before the index is open; [`ApiError::Search`] when reading fails.
    pub(crate) async fn marks(
        &self,
        criteria: Vec<SearchRequest>,
        nodes: Vec<i64>,
    ) -> Result<Vec<(i64, Vec<Mark>)>, ApiError> {
        let searcher = match &*lock(&self.0.search) {
            Search::Ready(s) => s.clone(),
            _ => return Err(ApiError::NoSearch),
        };
        self.with_content(move |conn| {
            let texts = talib_core::nodes::texts_by_ids(conn, &nodes)?;
            let marks = searcher
                .service
                .marks(conn, &criteria, &texts)
                .map_err(|e| ApiError::Search(e.to_string()))?;
            let mut by_node: HashMap<i64, Vec<Mark>> =
                texts.iter().map(|t| t.card.id).zip(marks).collect();
            Ok(nodes
                .into_iter()
                .filter_map(|n| Some((n, by_node.remove(&n)?)))
                .collect())
        })
        .await
    }

    /// The loopback server.
    #[must_use]
    pub fn loopback(&self) -> &LoopbackServer {
        &self.0.loopback
    }

    /// At launch: starts the loopback server if the user's setting says so (off with no user.db).
    ///
    /// # Errors
    /// [`ApiError::Conflict`] when its port cannot be listened on.
    pub async fn start_loopback(&self) -> Result<(), ApiError> {
        if !self.opened().user {
            return Ok(());
        }
        self.loopback().update(self, Ok).await.map(|_| ())
    }

    #[cfg(test)]
    fn pool(&self) -> Option<Arc<Pool>> {
        lock(&self.0.content).clone()
    }
}

async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use talib_core::search::Mode;

    #[test]
    fn the_places_come_from_the_environment_or_the_app_folders() {
        let (data, local, res) = (Path::new("/data"), Path::new("/local"), Path::new("/res"));
        let none = |_: &str| None;
        assert_eq!(
            Config::resolve(none, data, local, res),
            Config {
                content: ContentSource::Built {
                    packed: "/res/data".into(),
                    dir: "/local/content".into(),
                    free: None
                },
                user_db: "/data/user.db".into(),
            }
        );
        let env = |k: &str| match k {
            "TALIB_CONTENT_DB" => Some("/c.db".into()),
            "TALIB_INDEX_DIR" => Some("".into()),
            "TALIB_USER_DB" => Some("/u.db".into()),
            _ => None,
        };
        assert_eq!(
            Config::resolve(env, data, local, res),
            Config {
                content: ContentSource::Given {
                    db: "/c.db".into(),
                    index: None
                },
                user_db: "/u.db".into()
            }
        );
        let env = |k: &str| match k {
            "TALIB_PACKED" => Some("/p".into()),
            "TALIB_CONTENT_DIR" => Some("/d".into()),
            "TALIB_FREE_FILE" => Some("/f".into()),
            "TALIB_CONTENT_DB" => Some("".into()),
            _ => None,
        };
        assert_eq!(
            Config::resolve(env, data, local, res).content,
            ContentSource::Built {
                packed: "/p".into(),
                dir: "/d".into(),
                free: Some("/f".into())
            }
        );
    }

    // the time of a check, as user.db writes its times: leap days, the year's end, a century not leap
    #[test]
    fn a_time_is_written_in_utc_as_user_db_writes_it() {
        for (secs, want) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_798_761_599, "2026-12-31T23:59:59Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
        ] {
            assert_eq!(utc(secs), want);
        }
        assert_eq!(now_utc().len(), 20);
    }

    #[test]
    fn a_panic_message_is_read_from_either_kind_of_payload() {
        let p = std::panic::catch_unwind(|| panic!("boom")).unwrap_err();
        assert_eq!(panic_message(&*p), "boom");
        let n = 7;
        let p = std::panic::catch_unwind(|| panic!("boom {n}")).unwrap_err();
        assert_eq!(panic_message(&*p), "boom 7");
    }

    fn request(text: &str) -> SearchRequest {
        SearchRequest {
            mode: Mode::Exact,
            combine: Combine::Any,
            misspell: false,
            text: text.into(),
            book_ids: None,
        }
    }

    #[test]
    fn the_next_pages_of_a_search_do_not_search_again() {
        let cache = PageCache::default();
        let runs = std::cell::Cell::new(0);
        let find = |ids: Vec<i64>| {
            runs.set(runs.get() + 1);
            Ok(SearchResult::unranked(ids))
        };
        let key = |t: &str, extra: Vec<SearchRequest>| SearchKey {
            main: request(t),
            extra,
            exclude: vec![],
            filters: vec![],
        };
        assert_eq!(
            cache
                .found(key("a", vec![]), || find(vec![1, 2]))
                .unwrap()
                .ids,
            [1, 2]
        );
        assert_eq!(
            cache.found(key("a", vec![]), || find(vec![9])).unwrap().ids,
            [1, 2]
        );
        assert_eq!(runs.get(), 1);
        // another text, other books or another criterion is another search
        assert_eq!(
            cache.found(key("b", vec![]), || find(vec![3])).unwrap().ids,
            [3]
        );
        let mut books = key("b", vec![]);
        books.main.book_ids = Some(vec![1]);
        assert_eq!(cache.found(books, || find(vec![4])).unwrap().ids, [4]);
        assert_eq!(
            cache
                .found(key("b", vec![request("c")]), || find(vec![5]))
                .unwrap()
                .ids,
            [5]
        );
        assert_eq!(runs.get(), 4);
        // another topic, or the same topic without those under it, is another search
        let mut topic = key("b", vec![]);
        topic.filters = vec![Filter::Subject { id: 1, only: false }];
        assert_eq!(
            cache.found(topic.clone(), || find(vec![7])).unwrap().ids,
            [7]
        );
        assert_eq!(
            cache.found(topic.clone(), || find(vec![0])).unwrap().ids,
            [7]
        );
        topic.filters = vec![Filter::Subject { id: 1, only: true }];
        assert_eq!(cache.found(topic, || find(vec![8])).unwrap().ids, [8]);
        assert_eq!(runs.get(), 6);
        // a narrator is another filter
        let mut narrator = key("b", vec![]);
        narrator.filters = vec![Filter::Narrator(1)];
        assert_eq!(cache.found(narrator, || find(vec![9])).unwrap().ids, [9]);
        assert_eq!(runs.get(), 7);
        // a failed search is not kept
        let failed = cache.found(key("c", vec![]), || {
            Err(ApiError::Search("bad pattern".into()))
        });
        assert!(matches!(failed, Err(ApiError::Search(_))));
        assert_eq!(
            cache.found(key("c", vec![]), || find(vec![6])).unwrap().ids,
            [6]
        );
    }

    /// A content.db with one book, in `dir`.
    fn one_book(dir: &Path) -> PathBuf {
        let db = dir.join("c.db");
        let conn = Connection::open(&db).unwrap();
        talib_core::schema::Schema::load().create(&conn).unwrap();
        conn.execute_batch("INSERT INTO author (id, name) VALUES (1, 'a'); INSERT INTO book (id, title, author_id) VALUES (1, 'كتاب', 1);")
            .unwrap();
        db
    }

    /// Takes a lease of `pool` on another thread, given back at once: whether it came within `wait`.
    fn leased_within(pool: &Arc<Pool>, wait: std::time::Duration) -> bool {
        let (tx, rx) = std::sync::mpsc::channel();
        let p = Arc::clone(pool);
        std::thread::spawn(move || {
            let ok = p.lease().is_ok();
            tx.send(ok).ok();
        });
        rx.recv_timeout(wait) == Ok(true)
    }

    // a call while every connection is lent opens another, up to MAX; past MAX it waits for one given back
    #[test]
    fn a_call_opens_another_connection_up_to_the_most_then_waits() {
        let dir = tempfile::tempdir().unwrap();
        let pool = Arc::new(Pool::open(&one_book(dir.path())).unwrap());
        let mut lent = vec![pool.lease().unwrap()];
        assert!(
            leased_within(&pool, std::time::Duration::from_secs(10)),
            "a second connection, the first lent"
        );
        assert_eq!(pool.counts(), (1, 2));
        while lent.len() < Pool::MAX {
            lent.push(pool.lease().unwrap());
        }
        assert_eq!(pool.counts(), (0, Pool::MAX));
        assert!(!leased_within(&pool, std::time::Duration::from_millis(200)));
        lent.pop();
        // the waiting call took the connection given back and gave it back in turn
        let waited = std::time::Instant::now();
        while pool.counts() != (1, Pool::MAX) {
            assert!(waited.elapsed().as_secs() < 10, "{:?}", pool.counts());
            std::thread::yield_now();
        }
    }

    // a connection that cannot be opened (content.db gone) is not counted as open: the next call tries again
    #[test]
    fn a_connection_that_fails_to_open_is_not_counted() {
        let dir = tempfile::tempdir().unwrap();
        let db = one_book(dir.path());
        let pool = Pool::open(&db).unwrap();
        let first = pool.lease().unwrap();
        std::fs::remove_file(&db).unwrap();
        assert!(pool.lease().is_err());
        assert_eq!(pool.counts(), (0, 1));
        drop(first);
        assert_eq!(pool.counts(), (1, 1));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn calls_on_several_threads_share_the_pool() {
        let dir = tempfile::tempdir().unwrap();
        let db = one_book(dir.path());
        let state = AppState::open(Config {
            content: ContentSource::Given { db, index: None },
            user_db: dir.path().join("user.db"),
        });
        let mut tasks = Vec::new();
        for _ in 0..(Pool::MAX * 4) {
            let s = state.clone();
            tasks.push(tokio::spawn(async move {
                for _ in 0..20 {
                    let title = s
                        .with_content(|c| {
                            Ok(c.query_row("SELECT title FROM book WHERE id = 1", [], |r| {
                                r.get::<_, String>(0)
                            })?)
                        })
                        .await
                        .unwrap();
                    assert_eq!(title, "كتاب");
                }
            }));
        }
        for t in tasks {
            t.await.unwrap();
        }
        let (idle, open) = state.pool().unwrap().counts();
        assert!(open <= Pool::MAX, "{open}");
        assert_eq!(idle, open, "every connection came back");
    }
}
