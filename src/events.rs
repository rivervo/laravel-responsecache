//! The package's events.

use laravel::event::Event;

/// A cached response was served: `ResponseCacheHitEvent`. PHP passes the request; this event
/// carries its method and path.
#[derive(Debug, Clone, Event)]
pub struct ResponseCacheHit {
    /// The request's method.
    pub method: String,
    /// The request's path.
    pub path: String,
    /// How old the cached response is, when the debug headers are on.
    pub age_in_seconds: Option<i64>,
}

/// No cached response was found: `CacheMissedEvent`.
#[derive(Debug, Clone, Event)]
pub struct CacheMissed {
    /// The request's method.
    pub method: String,
    /// The request's path.
    pub path: String,
}

/// The cache is being cleared: `ClearingResponseCacheEvent`.
#[derive(Debug, Clone, Default, Event)]
pub struct ClearingResponseCache;

/// The cache was cleared: `ClearedResponseCacheEvent`.
#[derive(Debug, Clone, Default, Event)]
pub struct ClearedResponseCache;

/// Clearing the cache failed: `ClearingResponseCacheFailedEvent`.
#[derive(Debug, Clone, Default, Event)]
pub struct ClearingResponseCacheFailed;
