//! Cache profiles: which requests and responses are cached, and for how long.

use laravel::http::{Method, Request};

use crate::cached::CachedResponse;
use crate::config::ResponseCacheConfig;

/// Decides which requests and responses are cached: PHP's `CacheProfile` interface.
pub trait CacheProfile: Send + Sync {
    /// Whether the cache is on for this request: `enabled`.
    fn enabled(&self, _request: &Request, config: &ResponseCacheConfig) -> bool {
        config.enabled
    }

    /// Whether the request may be cached: `shouldCacheRequest`.
    fn should_cache_request(&self, request: &Request) -> bool;

    /// Whether the response may be cached: `shouldCacheResponse`.
    fn should_cache_response(&self, response: &CachedResponse) -> bool;

    /// A suffix of the cache key, so each user gets their own cached pages: `useCacheNameSuffix`.
    /// By default the key of the user logged in through the session guard, or `""` for guests.
    fn use_cache_name_suffix(&self, request: &Request) -> String {
        session_user_key(request)
    }

    /// How long to cache: `cacheLifetimeInSeconds`.
    fn cache_lifetime_in_seconds(&self, _request: &Request, config: &ResponseCacheConfig) -> u64 {
        config.lifetime_in_seconds
    }
}

/// Caches every successful or redirecting `GET` response with a text or JSON body, except AJAX
/// requests: PHP's `CacheAllSuccessfulGetRequests`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CacheAllSuccessfulGetRequests;

impl CacheProfile for CacheAllSuccessfulGetRequests {
    fn should_cache_request(&self, request: &Request) -> bool {
        if request.ajax() {
            return false;
        }
        request.method() == Method::GET
    }

    fn should_cache_response(&self, response: &CachedResponse) -> bool {
        has_cacheable_response_code(response) && has_cacheable_content_type(response)
    }
}

/// `hasCacheableResponseCode`: a `2xx` or `3xx` status.
#[must_use]
pub fn has_cacheable_response_code(response: &CachedResponse) -> bool {
    (200..400).contains(&response.status)
}

/// `hasCacheableContentType`: a `text/*` or JSON content type.
#[must_use]
pub fn has_cacheable_content_type(response: &CachedResponse) -> bool {
    let content_type = response.header("content-type").unwrap_or_default();
    content_type.starts_with("text/") || content_type.contains("/json") || content_type.contains("+json")
}

/// The key of the user logged in through the session guard, as PHP's `Auth::id()`, or `""`.
///
/// Laravel Rust keeps the session guard's user under `_auth.web`; this reads its `id`.
#[must_use]
pub fn session_user_key(request: &Request) -> String {
    let Some(session) = request.extension::<laravel::session::Session>() else {
        return String::new();
    };
    match session
        .get::<serde_json::Value>("_auth.web")
        .as_ref()
        .and_then(|stored| stored.get("id"))
    {
        Some(serde_json::Value::String(id)) => id.clone(),
        Some(serde_json::Value::Null) | None => String::new(),
        Some(id) => id.to_string(),
    }
}
