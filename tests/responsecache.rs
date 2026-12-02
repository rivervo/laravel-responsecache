//! A port of the PHP package's middleware, `ResponseCache` and command tests, where they map.

use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_responsecache::events::{CacheMissed, ResponseCacheHit};
use laravel_responsecache::{
    CacheFor, ResponseCache, ResponseCacheConfig, ResponseCacheServiceProvider, cache_response, cache_response_for,
    do_not_cache_response,
};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

async fn random() -> String {
    format!("value {}", COUNTER.fetch_add(1, Ordering::SeqCst))
}

async fn not_found() -> laravel::Result<String> {
    Err(laravel::abort(404))
}

async fn json() -> laravel::http::Json<serde_json::Value> {
    laravel::http::Json(serde_json::json!({ "value": COUNTER.fetch_add(1, Ordering::SeqCst) }))
}

fn configure(config: impl Fn(&mut ResponseCacheConfig) + Send + Sync + 'static) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("CACHE_STORE", "memory"), ("APP_DEBUG", "false")])
        .with_providers(|providers| {
            providers.add(ResponseCacheServiceProvider);
        })
        .with_config(move |settings, _| config(settings.section_mut::<ResponseCacheConfig>()))
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.get("/random", random).middleware(cache_response);
                route.post("/random", random).middleware(cache_response);
                route
                    .get("/uncached", random)
                    .middleware((cache_response, do_not_cache_response));
                route
                    .get("/short", random)
                    .middleware(cache_response_for(CacheFor::seconds(300)));
                route.get("/missing", not_found).middleware(cache_response);
                route.get("/json", json).middleware(cache_response);
            });
        })
}

fn create() -> Application {
    configure(|_| {}).create()
}

async fn body(app: &Application, uri: &str) -> String {
    app.get(uri).await.text()
}

#[laravel::test(app = create)]
async fn it_will_cache_a_get_request(app: Application) {
    let first = body(&app, "/api/random").await;
    assert_eq!(body(&app, "/api/random").await, first);
    assert_eq!(body(&app, "/api/short").await, body(&app, "/api/short").await);
}

#[laravel::test(app = create)]
async fn it_will_cache_json(app: Application) {
    let first = body(&app, "/api/json").await;
    assert_eq!(body(&app, "/api/json").await, first);
}

#[laravel::test(app = create)]
async fn it_will_not_cache_a_post_request(app: Application) {
    let first = app.post("/api/random").await.text();
    let second = app.post("/api/random").await.text();
    assert_ne!(first, second);
}

#[laravel::test(app = create)]
async fn it_will_not_cache_routes_with_the_do_not_cache_middleware(app: Application) {
    assert_ne!(body(&app, "/api/uncached").await, body(&app, "/api/uncached").await);
}

#[laravel::test(app = create)]
async fn it_will_not_cache_errors(app: Application) {
    app.get("/api/missing").await.assert_not_found();
    let request = laravel::http::Request::from_http(
        http::Request::builder()
            .uri("/api/missing")
            .header("host", "localhost")
            .body(Default::default())
            .unwrap(),
    );
    assert!(!ResponseCache::has_been_cached(&request).await.unwrap());
}

#[laravel::test(app = create)]
async fn ignored_query_parameters_share_the_cache(app: Application) {
    let first = body(&app, "/api/random?utm_source=mail").await;
    assert_eq!(body(&app, "/api/random").await, first);
    assert_ne!(body(&app, "/api/random?page=2").await, first);
}

fn create_with_bypass() -> Application {
    configure(|config| {
        config.bypass_header_name = Some("X-Bypass".to_owned());
        config.bypass_header_value = Some("yes".to_owned());
    })
    .create()
}

#[laravel::test(app = create_with_bypass)]
async fn the_bypass_header_skips_the_cache(app: Application) {
    let first = body(&app, "/api/random").await;
    let bypassed = app.get("/api/random").header("X-Bypass", "yes").await.text();
    assert_ne!(bypassed, first);
    let excluded = app.get("/api/random").header("X-Inertia", "true").await.text();
    assert_ne!(excluded, first);
}

fn create_disabled() -> Application {
    configure(|config| config.enabled = false).create()
}

#[laravel::test(app = create_disabled)]
async fn nothing_is_cached_when_disabled(app: Application) {
    assert_ne!(body(&app, "/api/random").await, body(&app, "/api/random").await);
}

fn create_with_debug() -> Application {
    configure(|config| config.debug = true).create()
}

#[laravel::test(app = create_with_debug)]
async fn debug_headers_tell_hits_from_misses(app: Application) {
    let events = laravel::event::fake();
    app.get("/api/random").await.assert_header("x-cache-status", "MISS");
    let hit = app.get("/api/random").await;
    hit.assert_header("x-cache-status", "HIT");
    hit.assert_header_present("x-cache-key");
    events.assert_dispatched_times::<CacheMissed>(1);
    events.assert_dispatched_times::<ResponseCacheHit>(1);
}

fn create_with_minimum_requests() -> Application {
    configure(|config| config.minimum_requests = 2).create()
}

#[laravel::test(app = create_with_minimum_requests)]
async fn it_caches_after_the_minimum_number_of_requests(app: Application) {
    let first = body(&app, "/api/random").await;
    let second = body(&app, "/api/random").await;
    assert_ne!(first, second);
    assert_eq!(body(&app, "/api/random").await, second);
}

#[laravel::test(app = create)]
async fn it_can_clear_and_forget(app: Application) {
    let first = body(&app, "/api/random").await;
    assert!(ResponseCache::clear().await.unwrap());
    let second = body(&app, "/api/random").await;
    assert_ne!(second, first);

    ResponseCache::forget(["/api/random"]).await.unwrap();
    assert_ne!(body(&app, "/api/random").await, second);
}

#[laravel::test(app = create)]
async fn the_clear_command_clears_the_cache(app: Application) {
    let first = body(&app, "/api/random").await;
    app.command("responsecache:clear").await.assert_successful();
    assert_ne!(body(&app, "/api/random").await, first);
}
