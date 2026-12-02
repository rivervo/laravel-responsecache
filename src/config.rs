//! The package's settings: `config/responsecache.php`.

use std::fmt;
use std::sync::Arc;

use laravel::config::Section;

use crate::profile::CacheProfile;
use crate::replacer::Replacer;

/// A custom cache profile, the `cache_profile` setting.
#[derive(Clone)]
pub struct CustomCacheProfile(pub(crate) Arc<dyn CacheProfile>);

impl fmt::Debug for CustomCacheProfile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("CustomCacheProfile")
    }
}

/// The replacers, the `replacers` setting.
#[derive(Clone)]
pub struct Replacers(pub(crate) Vec<Arc<dyn Replacer>>);

impl fmt::Debug for Replacers {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Replacers")
    }
}

impl Default for Replacers {
    fn default() -> Self {
        Self(vec![Arc::new(crate::replacer::CsrfTokenReplacer)])
    }
}

/// The package's settings: `config/responsecache.php`, with the same environment variables and
/// defaults.
#[derive(Debug, Clone, Section)]
pub struct ResponseCacheConfig {
    /// Turns the cache on or off: `enabled`, `RESPONSE_CACHE_ENABLED`.
    #[env("RESPONSE_CACHE_ENABLED", default = true)]
    pub enabled: bool,

    /// The cache store: `cache.store`, `RESPONSE_CACHE_DRIVER`. `None` uses the default store
    /// (PHP defaults to `file`).
    #[env("RESPONSE_CACHE_DRIVER")]
    pub cache_store: Option<String>,

    /// How long responses are cached: `cache.lifetime_in_seconds`, `RESPONSE_CACHE_LIFETIME`.
    /// One week by default.
    #[env("RESPONSE_CACHE_LIFETIME", default = 604_800)]
    pub lifetime_in_seconds: u64,

    /// How many times a URL must be requested before it's cached: `minimum_requests.count`,
    /// `RESPONSE_CACHE_MINIMUM_REQUESTS`.
    #[env("RESPONSE_CACHE_MINIMUM_REQUESTS", default = 1)]
    pub minimum_requests: i64,

    /// How long the request counts are kept: `minimum_requests.lifetime_in_seconds`,
    /// `RESPONSE_CACHE_MINIMUM_REQUESTS_LIFETIME`. One day by default.
    #[env("RESPONSE_CACHE_MINIMUM_REQUESTS_LIFETIME", default = 86_400)]
    pub minimum_requests_lifetime_in_seconds: u64,

    /// The store of the request counts: `minimum_requests.store`,
    /// `RESPONSE_CACHE_MINIMUM_REQUESTS_STORE`. `None` uses `cache_store`.
    #[env("RESPONSE_CACHE_MINIMUM_REQUESTS_STORE")]
    pub minimum_requests_store: Option<String>,

    /// A request header that skips the cache: `bypass.header_name`, `CACHE_BYPASS_HEADER_NAME`.
    #[env("CACHE_BYPASS_HEADER_NAME")]
    pub bypass_header_name: Option<String>,

    /// The value the bypass header must have: `bypass.header_value`, `CACHE_BYPASS_HEADER_VALUE`.
    #[env("CACHE_BYPASS_HEADER_VALUE")]
    pub bypass_header_value: Option<String>,

    /// Adds the debug headers: `debug.enabled`, `APP_DEBUG`.
    #[env("APP_DEBUG", default = false)]
    pub debug: bool,

    /// `debug.cache_time_header_name`.
    #[section(default = "X-Cache-Time".to_owned())]
    pub cache_time_header_name: String,

    /// `debug.cache_status_header_name`.
    #[section(default = "X-Cache-Status".to_owned())]
    pub cache_status_header_name: String,

    /// `debug.cache_age_header_name`.
    #[section(default = "X-Cache-Age".to_owned())]
    pub cache_age_header_name: String,

    /// `debug.cache_key_header_name`. Sent only when `debug` is on, as PHP sends it with
    /// `app.debug`.
    #[section(default = "X-Cache-Key".to_owned())]
    pub cache_key_header_name: String,

    /// Query parameters left out of the cache key: `ignored_query_parameters`.
    #[section(default = ["utm_source", "utm_medium", "utm_campaign", "utm_term", "utm_content", "gclid", "fbclid"].map(str::to_owned).to_vec())]
    pub ignored_query_parameters: Vec<String>,

    /// Requests with any of these headers skip the cache: `excluded_request_headers`.
    #[section(default = ["X-Livewire", "X-Livewire-Navigate", "X-Inertia"].map(str::to_owned).to_vec())]
    pub excluded_request_headers: Vec<String>,

    /// A custom cache profile: `cache_profile`. `None` caches all successful `GET` requests.
    pub cache_profile: Option<CustomCacheProfile>,

    /// The replacers: `replacers`. The CSRF token replacer by default.
    #[section(default = Replacers::default())]
    pub replacers: Replacers,
}

impl ResponseCacheConfig {
    /// Sets a custom cache profile: the `cache_profile` class.
    pub fn cache_profile(&mut self, profile: impl CacheProfile + 'static) -> &mut Self {
        self.cache_profile = Some(CustomCacheProfile(Arc::new(profile)));
        self
    }

    /// Sets the replacers: the `replacers` classes.
    pub fn replacers(&mut self, replacers: Vec<Arc<dyn Replacer>>) -> &mut Self {
        self.replacers = Replacers(replacers);
        self
    }

    pub(crate) fn profile(&self) -> Arc<dyn CacheProfile> {
        self.cache_profile.as_ref().map_or_else(
            || Arc::new(crate::profile::CacheAllSuccessfulGetRequests) as _,
            |custom| custom.0.clone(),
        )
    }
}

/// The application's settings, or the defaults outside an application.
pub(crate) fn current() -> ResponseCacheConfig {
    if laravel::context::Context::current().is_none() {
        return ResponseCacheConfig::default();
    }

    laravel::config()
        .get::<ResponseCacheConfig>()
        .cloned()
        .unwrap_or_default()
}
