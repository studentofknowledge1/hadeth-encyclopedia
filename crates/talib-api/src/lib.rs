//! talib-hadith's `/v1` API: axum routes over content.db, the search index and user.db, described by OpenAPI
//! (utoipa) with a Swagger page at `/docs` whose assets are in the binary. The app serves it in memory through its
//! custom URI scheme ([`dispatch`]), and on 127.0.0.1 when the user turns that on ([`LoopbackServer`], behind
//! [`guard::guarded`]).
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

mod error;
pub mod guard;
mod loopback;
pub mod routes;
mod state;

use axum::Router;
use axum::body::Body;
use axum::extract::DefaultBodyLimit;
use axum::http::{Method, Uri};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::router::UtoipaMethodRouterExt;
use utoipa_axum::routes;
use utoipa_swagger_ui::{Config as SwaggerConfig, SwaggerUi};

pub use error::{ApiError, ErrorBody};
pub use loopback::{DEFAULT_PORT, Loopback, LoopbackServer};
pub use state::{
    AppState, Config, ContentSource, Integrity, IntegrityState, Opened, Room, Setup, SetupState,
    write_whole,
};

/// Where the OpenAPI description is served.
pub const OPENAPI_PATH: &str = "/v1/openapi.json";
/// Where the Swagger page is.
pub const DOCS_PATH: &str = "/docs";
/// The largest backup `POST /v1/user/restore` reads (every other body keeps axum's 2 MB).
pub const RESTORE_LIMIT: usize = 256 << 20;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "talib-hadith",
        description = "The API of the talib-hadith app: the encyclopedia's content read-only (GET; the search is a \
                       POST of its criteria, read-only too), the user's own data (POST, user.db). Ids are content.db's \
                       ids. Every field of an answer is always sent; a missing value is null. Headings come as plain \
                       text (their XML entities decoded). On 127.0.0.1 a request must carry `Host: 127.0.0.1:<port>` \
                       or `localhost:<port>`, and a write `Content-Type: application/json`."
    ),
    tags(
        (name = "app", description = "The app and its data: what is open, the first-start build"),
        (name = "settings", description = "The user's settings, in user.db"),
        (name = "user data", description = "The user's comments, categories and scopes, in user.db"),
        (name = "search", description = "The full-text search, read-only"),
        (name = "nodes", description = "The texts (nodes) of the books, read-only"),
        (name = "books", description = "The books and their categories, read-only"),
        (name = "hadith", description = "A hadith's services, chains, judgments and takhreej, read-only"),
        (name = "narrators", description = "The narrators, read-only"),
        (name = "scholars", description = "The critics, the judges of hadith and the terminology's topics, read-only"),
        (name = "catalog", description = "Trees, indexes, lists and the catalog's views, read-only"),
    )
)]
struct ApiDoc;

/// Every route; with `trail`, the content routes' calls are kept in its trail (`GET /v1/trail`, routes/trail.rs):
/// they alone, never the user's routes, the settings or the status.
fn api(trail: Option<&AppState>) -> OpenApiRouter<AppState> {
    use routes::{settings, status, user};
    let content = content_routes();
    let content = match trail {
        Some(state) => content.route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            routes::trail::record,
        )),
        None => content,
    };
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(status::get))
        .routes(routes!(routes::trail::get))
        .routes(routes!(status::start_setup))
        .routes(routes!(settings::get, settings::post))
        .routes(routes!(user::categories, user::add_category))
        .routes(routes!(user::rename_category))
        .routes(routes!(user::move_category))
        .routes(routes!(user::delete_category))
        .routes(routes!(user::comments, user::add_comment))
        .routes(routes!(user::update_comment))
        .routes(routes!(user::delete_comment))
        .routes(routes!(user::scopes, user::add_scope))
        .routes(routes!(user::update_scope))
        .routes(routes!(user::delete_scope))
        .routes(routes!(user::export))
        // a backup is as large as the export made it: axum's 2 MB for a body is about 2,000 comments
        .routes(routes!(user::restore).layer(DefaultBodyLimit::max(RESTORE_LIMIT)))
        .routes(routes!(user::keep).layer(DefaultBodyLimit::max(RESTORE_LIMIT)))
        .merge(content)
}

/// The routes of the content (content.db and the search index), read-only: those a problem report's trail records.
fn content_routes() -> OpenApiRouter<AppState> {
    use routes::{books, catalog, hadith, narrators, nodes, scholars, search};
    OpenApiRouter::new()
        .routes(routes!(search::post))
        .routes(routes!(search::marks))
        .routes(routes!(nodes::node))
        .routes(routes!(nodes::ancestors))
        .routes(routes!(nodes::subjects))
        .routes(routes!(nodes::texts))
        .routes(routes!(nodes::cards))
        .routes(routes!(nodes::chapters))
        .routes(routes!(nodes::children))
        .routes(routes!(nodes::headings))
        .routes(routes!(nodes::on_page))
        .routes(routes!(books::book))
        .routes(routes!(books::summary))
        .routes(routes!(books::editions))
        .routes(routes!(books::narrator_counts))
        .routes(routes!(books::compare))
        .routes(routes!(books::categories))
        .routes(routes!(books::books_under))
        .routes(routes!(hadith::services))
        .routes(routes!(hadith::service_texts))
        .routes(routes!(hadith::isnads))
        .routes(routes!(hadith::chain_tree))
        .routes(routes!(hadith::judgments))
        .routes(routes!(hadith::judgments_by_scholar))
        .routes(routes!(hadith::soundness))
        .routes(routes!(hadith::takhreej))
        .routes(routes!(hadith::takhreej_groups))
        .routes(routes!(hadith::takhreej_sharing))
        .routes(routes!(hadith::takhreej_books))
        .routes(routes!(hadith::additions))
        .routes(routes!(hadith::witnesses))
        .routes(routes!(hadith::commentaries))
        .routes(routes!(hadith::counterparts))
        .routes(routes!(hadith::compound_matns))
        .routes(routes!(hadith::compound))
        .routes(routes!(hadith::by_chain))
        .routes(routes!(hadith::numbered))
        .routes(routes!(hadith::isnad))
        .routes(routes!(hadith::takhreej_group))
        .routes(routes!(hadith::compound_matn))
        .routes(routes!(hadith::matn_comparisons))
        .routes(routes!(narrators::list))
        .routes(routes!(narrators::narrator))
        .routes(routes!(narrators::teachers))
        .routes(routes!(narrators::students))
        .routes(routes!(narrators::hadiths_from))
        .routes(routes!(narrators::hadiths_from_by_form))
        .routes(routes!(narrators::biography))
        .routes(routes!(narrators::biography_entries))
        .routes(routes!(narrators::name_forms))
        .routes(routes!(narrators::name_forms_summed))
        .routes(routes!(narrators::form_hadiths))
        .routes(routes!(narrators::books))
        .routes(routes!(narrators::book_hadiths))
        .routes(routes!(narrators::mentions))
        .routes(routes!(narrators::sayings))
        .routes(routes!(narrators::sayings_by_critic))
        .routes(routes!(narrators::relations))
        .routes(routes!(narrators::relations_by_type))
        .routes(routes!(narrators::relation_pairs))
        .routes(routes!(narrators::relations_with))
        .routes(routes!(narrators::totals))
        .routes(routes!(narrators::in_books))
        .routes(routes!(narrators::names))
        .routes(routes!(narrators::grades))
        .routes(routes!(narrators::of_relation_type))
        .routes(routes!(scholars::jarh_terms))
        .routes(routes!(scholars::criticised_with))
        .routes(routes!(scholars::critics))
        .routes(routes!(scholars::critic_scholars))
        .routes(routes!(scholars::critic_sayings))
        .routes(routes!(scholars::sayings))
        .routes(routes!(scholars::judgment))
        .routes(routes!(scholars::judgments_by_id))
        .routes(routes!(scholars::judgment_scholars))
        .routes(routes!(scholars::verdicts))
        .routes(routes!(scholars::topic_scholars))
        .routes(routes!(scholars::topics_of_scholar))
        .routes(routes!(scholars::topic_sayings))
        .routes(routes!(scholars::topic_hits))
        .routes(routes!(scholars::controversy_services))
        .routes(routes!(catalog::tree_children))
        .routes(routes!(catalog::tree_search))
        .routes(routes!(catalog::index_kinds))
        .routes(routes!(catalog::index_items))
        .routes(routes!(catalog::subject_hits))
        .routes(routes!(catalog::subjects))
        .routes(routes!(catalog::subject_count))
        .routes(routes!(catalog::proverbs))
        .routes(routes!(catalog::attribute_nodes))
        .routes(routes!(catalog::view))
        .routes(routes!(catalog::lexicon_texts))
        .routes(routes!(catalog::tafsir))
        .routes(routes!(catalog::readings))
}

/// Every property of a schema an answer uses is required (utoipa leaves an `Option` out of `required`, though every
/// field is always sent, null when missing): the generated TS types are then exact. Request bodies keep utoipa's
/// (a defaulted field may be left out).
fn exact_answers(spec: utoipa::openapi::OpenApi) -> utoipa::openapi::OpenApi {
    let Ok(mut v) = serde_json::to_value(&spec) else {
        return spec;
    };
    let mut names = Vec::new();
    refs(
        &v["paths"]
            .as_object()
            .map(|p| p.values().flat_map(responses).collect::<Vec<_>>())
            .unwrap_or_default(),
        &mut names,
    );
    let mut i = 0;
    while i < names.len() {
        let schema = v["components"]["schemas"][&names[i]].clone();
        refs(&[schema], &mut names);
        i += 1;
    }
    for name in &names {
        if let Some(schema) = v["components"]["schemas"].get_mut(name) {
            require_all(schema);
        }
    }
    serde_json::from_value(v).unwrap_or(spec)
}

/// The responses of every operation of a path.
fn responses(item: &Value) -> Vec<Value> {
    item.as_object()
        .map(|ops| {
            ops.values()
                .filter_map(|op| op.get("responses").cloned())
                .collect()
        })
        .unwrap_or_default()
}

/// The component schemas named in `values`, added to `names` once each.
fn refs(values: &[Value], names: &mut Vec<String>) {
    fn walk(v: &Value, names: &mut Vec<String>) {
        match v {
            Value::Object(o) => {
                if let Some(Value::String(r)) = o.get("$ref")
                    && let Some(n) = r.strip_prefix("#/components/schemas/")
                    && !names.iter().any(|x| x == n)
                {
                    names.push(n.to_owned());
                }
                o.values().for_each(|x| walk(x, names));
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, names)),
            _ => {}
        }
    }
    values.iter().for_each(|v| walk(v, names));
}

fn require_all(v: &mut Value) {
    match v {
        Value::Object(o) => {
            if let Some(Value::Object(props)) = o.get("properties") {
                let required: Vec<Value> = props.keys().map(|k| Value::String(k.clone())).collect();
                o.insert("required".into(), Value::Array(required));
            }
            o.values_mut().for_each(require_all);
        }
        Value::Array(a) => a.iter_mut().for_each(require_all),
        _ => {}
    }
}

/// The OpenAPI description of every route.
#[must_use]
pub fn openapi() -> utoipa::openapi::OpenApi {
    exact_answers(api(None).into_openapi())
}

/// The whole API: the `/v1` routes, the OpenAPI description and the Swagger page, with no guard (in memory, the
/// app's own webview); the loopback server puts the guards around it.
pub fn router(state: AppState) -> Router {
    let (api, spec) = api(Some(&state)).split_for_parts();
    // the validator badge would call validator.swagger.io: the page makes no network call
    let docs = SwaggerUi::new(DOCS_PATH)
        .url(OPENAPI_PATH, exact_answers(spec))
        .config(SwaggerConfig::default().validator_url("none"));
    // every failure has the one error body, an unknown route or a wrong method too
    contained(
        api.with_state(state)
            .merge(docs)
            .fallback(no_route)
            .method_not_allowed_fallback(wrong_method),
    )
}

/// `router` with a panic while answering turned into a 500 `internal`: the request is answered all the same. Unanswered,
/// the window's fetch through the scheme would wait for ever (Tauri drops its responder, which answers nothing), and a
/// loopback client would lose its connection. The work on content.db and user.db runs on blocking threads, whose panics
/// are already a 500 ([`AppState::with_content`]); this covers the rest of a route.
fn contained(router: Router) -> Router {
    router.layer(axum::middleware::from_fn(contain))
}

async fn contain(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    match tokio::spawn(next.run(req)).await {
        Ok(res) => res,
        Err(e) => ApiError::Internal(match e.try_into_panic() {
            Ok(p) => format!("the request stopped: {}", state::panic_message(&*p)),
            Err(e) => e.to_string(),
        })
        .into_response(),
    }
}

async fn no_route(method: Method, uri: Uri) -> ApiError {
    ApiError::NotFound(format!("no route {method} {}", uri.path()))
}

async fn wrong_method(method: Method, uri: Uri) -> ApiError {
    ApiError::MethodNotAllowed(format!("{} does not take {method}", uri.path()))
}

/// One request through the router, as the app's custom URI scheme hands it over; with no router yet
/// (the app is setting it up), a 503 `starting`.
pub async fn dispatch(
    router: Option<Router>,
    req: http::Request<Vec<u8>>,
) -> http::Response<Vec<u8>> {
    let Some(router) = router else {
        return ApiError::Starting.into_http();
    };
    let res = match router.oneshot(req.map(Body::from)).await {
        Ok(res) => res,
        Err(never) => match never {},
    };
    let (parts, body) = res.into_parts();
    match body.collect().await {
        Ok(b) => http::Response::from_parts(parts, b.to_bytes().to_vec()),
        Err(e) => ApiError::Internal(e.to_string()).into_http(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::get;

    async fn boom() -> &'static str {
        panic!("boom")
    }

    // a route that panics is answered, a 500 `internal` naming the panic, through the scheme's dispatch as through
    // the router; the next request is served as before
    #[tokio::test]
    async fn a_panic_in_a_route_is_a_500_not_a_request_left_unanswered() {
        let app = contained(
            Router::new()
                .route("/boom", get(boom))
                .route("/fine", get(|| async { "fine" })),
        );
        let req = |path: &str| {
            http::Request::get(format!("talib://localhost{path}"))
                .body(Vec::new())
                .unwrap()
        };
        let res = dispatch(Some(app.clone()), req("/boom")).await;
        assert_eq!(res.status(), http::StatusCode::INTERNAL_SERVER_ERROR);
        let body: Value = serde_json::from_slice(res.body()).unwrap();
        assert_eq!(body["error"], "internal");
        assert_eq!(body["message"], "internal error: the request stopped: boom");
        let res = dispatch(Some(app), req("/fine")).await;
        assert_eq!(
            (res.status(), res.body().as_slice()),
            (http::StatusCode::OK, b"fine".as_slice())
        );
    }
}
