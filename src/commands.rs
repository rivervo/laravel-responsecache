//! The `responsecache:clear` command.

use laravel::console::{Console, command};

use crate::response_cache::ResponseCache;

/// Clear the response cache.
#[command("responsecache:clear")]
pub async fn clear(
    /// (optional) Forget only this URL's cached response.
    #[arg(long)]
    url: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    match url {
        Some(url) => ResponseCache::forget([url]).await?,
        None => {
            ResponseCache::clear().await?;
        }
    }
    console.info("Response cache cleared!");
    Ok(0)
}
