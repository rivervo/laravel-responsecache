//! The service provider: `ResponseCacheServiceProvider`.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers the [`ResponseCacheConfig`](crate::ResponseCacheConfig) section and the
/// `responsecache:clear` command:
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_responsecache::ResponseCacheServiceProvider);
///     })
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ResponseCacheServiceProvider;

impl ServiceProvider for ResponseCacheServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
