//! Replacers: parts of a response that differ per visitor, swapped out before caching.

use crate::cached::CachedResponse;

/// Swaps a per-visitor part of a response for a placeholder before caching, and back when the
/// cached response is served: PHP's `Replacer` interface.
pub trait Replacer: Send + Sync {
    /// Before caching: `prepareResponseToCache`.
    fn prepare_response_to_cache(&self, response: &mut CachedResponse);

    /// When serving: `replaceInCachedResponse`.
    fn replace_in_cached_response(&self, response: &mut CachedResponse);
}

const CSRF_PLACEHOLDER: &str = "<laravel-responsecache-csrf-token-here>";

/// Keeps each visitor's CSRF token out of the cache: PHP's `CsrfTokenReplacer`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CsrfTokenReplacer;

fn csrf_token() -> Option<String> {
    laravel::session::csrf_token().ok().filter(|token| !token.is_empty())
}

impl Replacer for CsrfTokenReplacer {
    fn prepare_response_to_cache(&self, response: &mut CachedResponse) {
        if response.content.is_empty() {
            return;
        }
        let Some(token) = csrf_token() else {
            return;
        };
        if response.content.contains(&token) {
            response.content = response.content.replace(&token, CSRF_PLACEHOLDER);
        }
    }

    fn replace_in_cached_response(&self, response: &mut CachedResponse) {
        if response.content.is_empty() || !response.content.contains(CSRF_PLACEHOLDER) {
            return;
        }
        let Some(token) = csrf_token() else {
            return;
        };
        response.content = response.content.replace(CSRF_PLACEHOLDER, &token);
    }
}
