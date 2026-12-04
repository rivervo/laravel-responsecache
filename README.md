# Response cache for Laravel Rust

`laravel-responsecache` is a port of [spatie/laravel-responsecache](https://github.com/spatie/laravel-responsecache) to [Laravel Rust](https://crates.io/crates/laravel-rust). It caches whole responses, so a repeated request is served from the cache without running your handler.

> [!NOTE]
> This is a community port maintained by [Rivervo](https://github.com/rivervo). It is not an official Spatie package. It follows spatie/laravel-responsecache **8.7.0**: the same settings and environment variables, cache profile, cache keys (`xxh128` of the host, the normalized URI, the method and the user), stored format, CSRF token replacer, debug headers, events and `responsecache:clear` command, with Rust naming. All credit for the design goes to [Spatie](https://spatie.be) and the package's contributors.

- [Installation](#installation)
- [Caching responses](#caching-responses)
- [What gets cached](#what-gets-cached)
- [Clearing the cache](#clearing-the-cache)
- [Settings](#settings)
- [Custom cache profiles and replacers](#custom-cache-profiles-and-replacers)
- [Events](#events)
- [Testing](#testing)
- [Differences from PHP](#differences-from-php)
- [Not yet ported (planned for a later release)](#not-yet-ported-planned-for-a-later-release)
- [License](#license)

## Installation

```shell
cargo add laravel-responsecache
```

Register the service provider in `src/app.rs`. It adds the settings section and the `responsecache:clear` command:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_responsecache::ResponseCacheServiceProvider);
    })
```

## Caching responses

Add the `cache_response` middleware to the `web` group, or to the routes you want cached:

```rust
use laravel_responsecache::{CacheFor, cache_response, cache_response_for, do_not_cache_response};

route.get("/", home).middleware(cache_response);

// A lifetime for these routes: CacheResponse::for(300)
route.get("/news", news).middleware(cache_response_for(CacheFor::seconds(300)));

// Never cache: DoNotCacheResponse
route.get("/account", account).middleware(do_not_cache_response);
```

A handler can also call `laravel_responsecache::do_not_cache()` to keep its response out of the cache.

## What gets cached

The default profile, `CacheAllSuccessfulGetRequests`, caches `GET` requests that aren't AJAX requests, when the response is `2xx` or `3xx` with a `text/*` or JSON content type. Each logged-in user gets their own cached pages: the cache key includes the user's key. Query parameters such as `utm_source` and `gclid` are left out of the key, and requests with an `X-Inertia` or Livewire header aren't cached.

Before a response is cached, the CSRF token is replaced by a placeholder, and `Set-Cookie` and `ETag` headers are removed. When the cached response is served, the visitor's own CSRF token is put back.

## Clearing the cache

```rust
use laravel_responsecache::ResponseCache;

ResponseCache::clear().await?;                          // the whole cache store
ResponseCache::forget(["/some-uri", "/other-uri"]).await?; // guests' GET responses for these URIs

ResponseCache::select_cached_items()
    .with_post_method()
    .using_suffix("100")                                // the user with key 100
    .for_urls(["/some-uri"])
    .forget()
    .await?;
```

```shell
laravel responsecache:clear
laravel responsecache:clear --url=/some-uri
```

As in PHP, `clear` flushes the whole cache store, so give the response cache its own store with `RESPONSE_CACHE_DRIVER` when the store holds other data.

## Settings

The `ResponseCacheConfig` section is PHP's `config/responsecache.php`:

| Field | Environment variable | Default |
| --- | --- | --- |
| `enabled` | `RESPONSE_CACHE_ENABLED` | `true` |
| `cache_store` | `RESPONSE_CACHE_DRIVER` | the default store |
| `lifetime_in_seconds` | `RESPONSE_CACHE_LIFETIME` | one week |
| `minimum_requests` | `RESPONSE_CACHE_MINIMUM_REQUESTS` | `1` |
| `minimum_requests_lifetime_in_seconds` | `RESPONSE_CACHE_MINIMUM_REQUESTS_LIFETIME` | one day |
| `minimum_requests_store` | `RESPONSE_CACHE_MINIMUM_REQUESTS_STORE` | `cache_store` |
| `bypass_header_name` / `bypass_header_value` | `CACHE_BYPASS_HEADER_NAME` / `CACHE_BYPASS_HEADER_VALUE` | none |
| `debug` | `APP_DEBUG` | `false` |
| `cache_time_header_name`, `cache_status_header_name`, `cache_age_header_name`, `cache_key_header_name` | | `X-Cache-Time`, `X-Cache-Status`, `X-Cache-Age`, `X-Cache-Key` |
| `ignored_query_parameters` | | `utm_source`, `utm_medium`, `utm_campaign`, `utm_term`, `utm_content`, `gclid`, `fbclid` |
| `excluded_request_headers` | | `X-Livewire`, `X-Livewire-Navigate`, `X-Inertia` |

With `debug`, responses carry `X-Cache-Status: HIT` or `MISS`, the cache key, and the cached time and age.

## Custom cache profiles and replacers

Implement `CacheProfile` (PHP's interface of the same name) and set it in the config:

```rust
struct CacheHomePageOnly;

impl CacheProfile for CacheHomePageOnly {
    fn should_cache_request(&self, request: &Request) -> bool {
        request.path() == "/"
    }

    fn should_cache_response(&self, response: &CachedResponse) -> bool {
        laravel_responsecache::has_cacheable_response_code(response)
    }
}

config.section_mut::<ResponseCacheConfig>().cache_profile(CacheHomePageOnly);
```

A profile can also change `enabled`, `cache_lifetime_in_seconds` and `use_cache_name_suffix`. Replacers implement `Replacer` and are set with `replacers(vec![...])`.

## Events

`laravel_responsecache::events` has `ResponseCacheHit`, `CacheMissed`, `ClearingResponseCache`, `ClearedResponseCache` and `ClearingResponseCacheFailed`, PHP's events of the same names.

## Testing

```shell
cargo test --all-features
```

## Differences from PHP

- The response is cached before it's sent, not in the middleware's `terminate` step.
- `ResponseCacheHit` and `CacheMissed` carry the request's method and path instead of the request object.
- The cache key's user is read from the session guard, so users authenticated only by a request guard (such as API tokens) share guests' cache unless the profile's `use_cache_name_suffix` returns their key.
- The default store is the application's default cache store; PHP defaults to `file`.
- PHP's `CacheResponse::for()` middleware argument is `cache_response_for(CacheFor::seconds(..))`.

## Not yet ported (planned for a later release)

- Cache tags (`cache.tag`, tags in `CacheResponse::for`): Laravel Rust's cache has no tags.
- Route attributes (`#[Cache]`, `#[FlexibleCache]`, `#[NoCache]`) and the flexible (stale-while-revalidate) middleware.
- File responses (`BinaryFileResponse`) and a custom serializer or hasher class.

## License

MIT. See [LICENSE.md](LICENSE.md).
