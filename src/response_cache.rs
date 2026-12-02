//! `ResponseCache`: the PHP package's service and facade.

use laravel::cache::Repository;
use laravel::http::Request;
use laravel::time::SignedDuration;

use crate::cached::CachedResponse;
use crate::config::{self, ResponseCacheConfig};
use crate::events::{ClearedResponseCache, ClearingResponseCache, ClearingResponseCacheFailed};
use crate::hasher::{RequestKey, hash_for};

const DO_NOT_CACHE: &str = "laravel_responsecache.do_not_cache";

/// The response cache: PHP's `ResponseCache` class and facade.
#[derive(Debug, Clone, Copy, Default)]
pub struct ResponseCache;

/// The configured store.
pub(crate) fn store(config: &ResponseCacheConfig) -> laravel::Result<Repository> {
    match &config.cache_store {
        Some(name) => laravel::cache::store(name),
        None => laravel::cache::manager().default_store(),
    }
}

/// The cache name suffix: the profile's, by default the logged-in user's key.
pub(crate) fn cache_name_suffix(request: &Request) -> String {
    config::current().profile().use_cache_name_suffix(request)
}

impl ResponseCache {
    /// Whether the cache is on for `request`: `enabled`.
    #[must_use]
    pub fn enabled(request: &Request) -> bool {
        let config = config::current();
        config.profile().enabled(request, &config)
    }

    /// Whether `request` skips the cache because of an excluded header or the bypass header:
    /// `shouldBypass`.
    #[must_use]
    pub fn should_bypass(request: &Request) -> bool {
        let config = config::current();
        if config
            .excluded_request_headers
            .iter()
            .any(|header| request.header(header.as_str()).is_some())
        {
            return true;
        }
        let (Some(name), Some(value)) = (&config.bypass_header_name, &config.bypass_header_value) else {
            return false;
        };
        if name.is_empty() || value.is_empty() {
            return false;
        }
        request.header(name.as_str()) == Some(value.as_str())
    }

    /// Whether `response` to `request` should be cached: `shouldCache`.
    ///
    /// # Errors
    ///
    /// Fails when counting requests in the cache fails.
    pub async fn should_cache(request: &Request, response: &CachedResponse) -> laravel::Result<bool> {
        if !config::current().profile().should_cache_request(request) {
            return Ok(false);
        }
        Self::should_cache_response(response, &Self::hash_for(request)).await
    }

    /// `shouldCache` after the request check: the do-not-cache mark, the profile's response check
    /// and the minimum number of requests.
    pub(crate) async fn should_cache_response(response: &CachedResponse, cache_key: &str) -> laravel::Result<bool> {
        if laravel::context::Context::current().is_some()
            && laravel::context::get_hidden::<bool>(DO_NOT_CACHE).unwrap_or(false)
        {
            return Ok(false);
        }
        let config = config::current();
        if !config.profile().should_cache_response(response) {
            return Ok(false);
        }
        Self::has_minimum_requests(cache_key, &config).await
    }

    /// `hasMinimumRequests`.
    async fn has_minimum_requests(cache_key: &str, config: &ResponseCacheConfig) -> laravel::Result<bool> {
        if config.minimum_requests <= 1 {
            return Ok(true);
        }
        let key = format!("responsecache-requests-{cache_key}");
        let store = match config.minimum_requests_store.as_deref().filter(|name| !name.is_empty()) {
            Some(name) => laravel::cache::store(name)?,
            None => store(config)?,
        };
        let lifetime = seconds(config.minimum_requests_lifetime_in_seconds);
        let requests = store.increment_or_add(&key, 1, lifetime).await?;
        Ok(requests >= config.minimum_requests)
    }

    /// The cache key of `request`.
    #[must_use]
    pub fn hash_for(request: &Request) -> String {
        let key = RequestKey::of(request, cache_name_suffix(request));
        hash_for(&key, &config::current())
    }

    /// Caches `response` for `request`: `cacheResponse`. `lifetime_in_seconds` defaults to the
    /// profile's lifetime.
    ///
    /// # Errors
    ///
    /// Fails when the cache fails.
    pub async fn cache_response(
        request: &Request,
        response: &CachedResponse,
        lifetime_in_seconds: Option<u64>,
    ) -> laravel::Result<()> {
        let config = config::current();
        let lifetime =
            lifetime_in_seconds.unwrap_or_else(|| config.profile().cache_lifetime_in_seconds(request, &config));
        Self::put(&Self::hash_for(request), response, lifetime).await
    }

    pub(crate) async fn put(
        cache_key: &str,
        response: &CachedResponse,
        lifetime_in_seconds: u64,
    ) -> laravel::Result<()> {
        let serialized = serde_json::to_string(response).map_err(|error| laravel::Error::msg(error.to_string()))?;
        store(&config::current())?
            .put(cache_key, serialized, seconds(lifetime_in_seconds))
            .await
    }

    /// Whether a response to `request` is cached: `hasBeenCached`.
    ///
    /// # Errors
    ///
    /// Fails when the cache fails.
    pub async fn has_been_cached(request: &Request) -> laravel::Result<bool> {
        let config = config::current();
        if !config.enabled {
            return Ok(false);
        }
        store(&config)?.has(&Self::hash_for(request)).await
    }

    /// The cached response to `request`: `getCachedResponseFor`.
    ///
    /// # Errors
    ///
    /// Fails when the cache fails or the cached value can't be read.
    pub async fn get_cached_response_for(request: &Request) -> laravel::Result<Option<CachedResponse>> {
        let config = config::current();
        let Some(serialized) = store(&config)?.get::<String>(&Self::hash_for(request)).await? else {
            return Ok(None);
        };
        serde_json::from_str(&serialized)
            .map(Some)
            .map_err(|_| laravel::Error::msg(format!("Could not unserialize serialized response `{serialized}`")))
    }

    /// Clears the whole cache store: `clear`. Dispatches `ClearingResponseCache`, then
    /// `ClearedResponseCache` or `ClearingResponseCacheFailed`.
    ///
    /// # Errors
    ///
    /// Fails when dispatching an event fails.
    pub async fn clear() -> laravel::Result<bool> {
        laravel::event::dispatch(ClearingResponseCache).await?;
        let result = match store(&config::current()) {
            Ok(store) => store.flush().await.is_ok(),
            Err(_) => false,
        };
        if result {
            laravel::event::dispatch(ClearedResponseCache).await?;
        } else {
            laravel::event::dispatch(ClearingResponseCacheFailed).await?;
        }
        Ok(result)
    }

    /// Forgets the cached `GET` responses of `uris` for guests: `forget`.
    ///
    /// # Errors
    ///
    /// Fails when the cache fails.
    pub async fn forget<S: AsRef<str>>(uris: impl IntoIterator<Item = S>) -> laravel::Result<()> {
        laravel::event::dispatch(ClearingResponseCache).await?;
        Self::select_cached_items().for_urls(uris).forget().await?;
        laravel::event::dispatch(ClearedResponseCache).await
    }

    /// Selects cached items to forget, by URL, method and suffix: `selectCachedItems`.
    #[must_use]
    pub fn select_cached_items() -> CacheItemSelector {
        CacheItemSelector::default()
    }
}

/// Selects cached responses by URL: PHP's `CacheItemSelector`.
#[derive(Debug, Clone)]
pub struct CacheItemSelector {
    urls: Vec<String>,
    method: String,
    suffix: String,
}

impl Default for CacheItemSelector {
    fn default() -> Self {
        Self {
            urls: Vec::new(),
            method: "GET".to_owned(),
            suffix: String::new(),
        }
    }
}

impl CacheItemSelector {
    /// The URLs, relative or absolute: `forUrls`.
    #[must_use]
    pub fn for_urls<S: AsRef<str>>(mut self, urls: impl IntoIterator<Item = S>) -> Self {
        self.urls = urls.into_iter().map(|url| url.as_ref().to_owned()).collect();
        self
    }

    /// `withPutMethod`.
    #[must_use]
    pub fn with_put_method(mut self) -> Self {
        "PUT".clone_into(&mut self.method);
        self
    }

    /// `withPatchMethod`.
    #[must_use]
    pub fn with_patch_method(mut self) -> Self {
        "PATCH".clone_into(&mut self.method);
        self
    }

    /// `withPostMethod`.
    #[must_use]
    pub fn with_post_method(mut self) -> Self {
        "POST".clone_into(&mut self.method);
        self
    }

    /// The cache name suffix, such as a user's key: `usingSuffix`.
    #[must_use]
    pub fn using_suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// Forgets the selected responses: `forget`.
    ///
    /// # Errors
    ///
    /// Fails when the cache fails.
    pub async fn forget(&self) -> laravel::Result<()> {
        let config = config::current();
        let store = store(&config)?;
        for url in &self.urls {
            let absolute = if url.starts_with("http://") || url.starts_with("https://") {
                url.clone()
            } else {
                laravel::url::to(url)
            };
            let key = request_key(&absolute, &self.method, &self.suffix);
            store.forget(&hash_for(&key, &config)).await?;
        }
        Ok(())
    }
}

/// The key parts of an absolute URL.
fn request_key(url: &str, method: &str, suffix: &str) -> RequestKey {
    let without_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    let (authority, rest) = without_scheme
        .split_once('/')
        .map_or((without_scheme, ""), |(a, r)| (a, r));
    let host = authority.split(':').next().unwrap_or_default().to_owned();
    let (path, query) = match rest.split_once('?') {
        Some((path, query)) => (path, Some(query.to_owned())),
        None => (rest, None),
    };
    RequestKey {
        host,
        path: format!("/{path}"),
        query,
        method: method.to_owned(),
        suffix: suffix.to_owned(),
    }
}

pub(crate) fn seconds(seconds: u64) -> SignedDuration {
    SignedDuration::from_secs(i64::try_from(seconds).unwrap_or(i64::MAX))
}

/// Marks the current request as not cacheable: what PHP's `DoNotCacheResponse` middleware sets.
pub fn do_not_cache() {
    laravel::context::add_hidden(DO_NOT_CACHE, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_keys_of_urls() {
        let key = request_key("https://example.com:8080/blog/post?a=1", "GET", "");
        assert_eq!(key.host, "example.com");
        assert_eq!(key.path, "/blog/post");
        assert_eq!(key.query.as_deref(), Some("a=1"));
        assert_eq!(request_key("http://example.com", "GET", "").path, "/");
    }
}
