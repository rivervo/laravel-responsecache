//! Speed up your Laravel Rust application by caching entire responses: a port of
//! [spatie/laravel-responsecache](https://github.com/spatie/laravel-responsecache). See the
//! [README](https://github.com/rivervo/laravel-responsecache) for the guide.

mod cached;
mod commands;
mod config;
pub mod events;
mod hasher;
mod middleware;
mod profile;
mod provider;
mod replacer;
mod response_cache;

pub use crate::cached::CachedResponse;
pub use crate::config::{CustomCacheProfile, Replacers, ResponseCacheConfig};
pub use crate::hasher::{RequestKey, hash_for};
pub use crate::middleware::{CacheFor, cache_response, cache_response_for, do_not_cache_response};
pub use crate::profile::{
    CacheAllSuccessfulGetRequests, CacheProfile, has_cacheable_content_type, has_cacheable_response_code,
    session_user_key,
};
pub use crate::provider::ResponseCacheServiceProvider;
pub use crate::replacer::{CsrfTokenReplacer, Replacer};
pub use crate::response_cache::{CacheItemSelector, ResponseCache, do_not_cache};
