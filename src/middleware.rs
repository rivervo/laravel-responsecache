//! The `CacheResponse` and `DoNotCacheResponse` middleware.

use laravel::http::{Next, Request, Response, middleware};

use crate::cached::CachedResponse;
use crate::config;
use crate::events::{CacheMissed, ResponseCacheHit};
use crate::response_cache::{ResponseCache, do_not_cache};

/// The settings of one route's cache: PHP's `CacheResponse::for($lifetime)`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CacheFor {
    /// How long to cache, in seconds. `None` uses the profile's lifetime.
    pub lifetime_in_seconds: Option<u64>,
}

impl CacheFor {
    /// Caches for `seconds`.
    #[must_use]
    pub const fn seconds(seconds: u64) -> Self {
        Self {
            lifetime_in_seconds: Some(seconds),
        }
    }
}

/// Serves cached responses and caches new ones: PHP's `CacheResponse` middleware. Add it to the
/// `web` group or to routes:
///
/// ```ignore
/// route.get("/", home).middleware(laravel_responsecache::cache_response);
/// ```
#[middleware]
pub async fn cache_response(request: Request, next: Next) -> laravel::Result<Response> {
    handle(request, next, CacheFor::default()).await
}

/// [`cache_response`] with a lifetime for these routes: `CacheResponse::for(300)`.
///
/// ```ignore
/// route.get("/news", news).middleware(laravel_responsecache::cache_response_for(CacheFor::seconds(300)));
/// ```
#[middleware]
pub async fn cache_response_for(request: Request, next: Next, cache_for: CacheFor) -> laravel::Result<Response> {
    handle(request, next, cache_for).await
}

/// Never caches these routes: PHP's `DoNotCacheResponse` middleware.
#[middleware]
pub async fn do_not_cache_response(request: Request, next: Next) -> Response {
    do_not_cache();
    next.run(request).await
}

async fn handle(request: Request, next: Next, cache_for: CacheFor) -> laravel::Result<Response> {
    if !ResponseCache::enabled(&request) || ResponseCache::should_bypass(&request) {
        return Ok(next.run(request).await);
    }
    let config = config::current();
    let cache_key = ResponseCache::hash_for(&request);

    if let Some(response) = cached_response(&request, &cache_key).await {
        return Ok(response);
    }

    let method = request.method().to_string();
    let path = request.path().to_owned();
    let profile = config.profile();
    let request_cacheable = profile.should_cache_request(&request);
    let lifetime = cache_for
        .lifetime_in_seconds
        .unwrap_or_else(|| profile.cache_lifetime_in_seconds(&request, &config));
    let response = next.run(request).await;
    let (cached, mut response) = CachedResponse::read(response).await?;

    if request_cacheable && ResponseCache::should_cache_response(&cached, &cache_key).await? {
        let mut to_cache = cached;
        to_cache.remove_header(&config.cache_status_header_name);
        if config.debug {
            to_cache.set_header(
                &config.cache_time_header_name,
                laravel::now().strftime("%a, %d %b %Y %H:%M:%S %z").to_string(),
            );
        }
        let content = to_cache.content.clone();
        for replacer in &config.replacers.0 {
            replacer.prepare_response_to_cache(&mut to_cache);
        }
        if to_cache.content != content {
            to_cache.remove_header("etag");
        }
        to_cache.remove_header("set-cookie");
        ResponseCache::put(&cache_key, &to_cache, lifetime).await?;
    }

    if config.debug {
        set_header(&mut response, &config.cache_status_header_name, "MISS");
        set_header(&mut response, &config.cache_key_header_name, &cache_key);
    }
    laravel::event::dispatch(CacheMissed { method, path }).await?;
    Ok(response)
}

/// `getCachedResponse`: the cached response, with the replacers and debug headers applied.
async fn cached_response(request: &Request, cache_key: &str) -> Option<Response> {
    let config = config::current();
    let mut cached = match ResponseCache::get_cached_response_for(request).await {
        Ok(Some(cached)) => cached,
        Ok(None) => return None,
        Err(error) => {
            tracing::error!("Could not serve cached response: {error}");
            return None;
        }
    };

    let age_in_seconds = cached
        .header(&config.cache_time_header_name)
        .and_then(|time| laravel::time::Timestamp::strptime("%a, %d %b %Y %H:%M:%S %z", time).ok())
        .map(|time| (laravel::now().timestamp().as_second() - time.as_second()).abs());

    let event = ResponseCacheHit {
        method: request.method().to_string(),
        path: request.path().to_owned(),
        age_in_seconds,
    };
    if laravel::event::dispatch(event).await.is_err() {
        return None;
    }

    if config.debug {
        cached.set_header(&config.cache_status_header_name, "HIT");
        if let Some(age) = age_in_seconds {
            cached.set_header(&config.cache_age_header_name, age.to_string());
        }
        cached.set_header(&config.cache_key_header_name, cache_key);
    }
    cached.remove_header("set-cookie");
    let content = cached.content.clone();
    for replacer in &config.replacers.0 {
        replacer.replace_in_cached_response(&mut cached);
    }
    if cached.content != content {
        cached.remove_header("etag");
    }
    Some(cached.to_response())
}

fn set_header(response: &mut Response, name: &str, value: &str) {
    if let (Ok(name), Ok(value)) = (http::HeaderName::try_from(name), http::HeaderValue::try_from(value)) {
        response.headers_mut().insert(name, value);
    }
}
