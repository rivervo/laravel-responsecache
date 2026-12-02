//! `DefaultHasher`: the cache key of a request.

use laravel::http::Request;

use crate::config::ResponseCacheConfig;

/// The parts of a request that make its cache key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestKey {
    /// The host.
    pub host: String,
    /// The path, starting with `/`.
    pub path: String,
    /// The query string, without `?`.
    pub query: Option<String>,
    /// The method, such as `GET`.
    pub method: String,
    /// The cache name suffix: the user's key when someone is logged in.
    pub suffix: String,
}

impl RequestKey {
    /// The key parts of `request`, with `suffix`.
    #[must_use]
    pub fn of(request: &Request, suffix: String) -> Self {
        let host = request.header("host").map_or_else(|| request.host(), str::to_owned);
        let host = host.split(':').next().unwrap_or_default().to_owned();
        Self {
            host,
            path: request.path().to_owned(),
            query: request.uri().query().map(str::to_owned),
            method: request.method().to_string(),
            suffix,
        }
    }
}

/// The cache key: PHP's `DefaultHasher::getHashFor`, an `xxh128` hash of `responsecache`, the
/// host, the normalized URI, the method and the suffix, joined with `-`.
#[must_use]
pub fn hash_for(key: &RequestKey, config: &ResponseCacheConfig) -> String {
    let query = normalized_query_string(key.query.as_deref(), &config.ignored_query_parameters);
    let uri = if query.is_empty() {
        key.path.clone()
    } else {
        format!("{}?{query}", key.path)
    };
    let joined = ["responsecache", &key.host, &uri, &key.method, &key.suffix].join("-");
    format!("{:032x}", xxhash_rust::xxh3::xxh3_128(joined.as_bytes()))
}

/// `getNormalizedQueryString`: the query string without the ignored parameters.
fn normalized_query_string(query: Option<&str>, ignored: &[String]) -> String {
    let Some(query) = query.filter(|query| !query.is_empty()) else {
        return String::new();
    };
    if ignored.is_empty() {
        return query.to_owned();
    }
    let parameters: Vec<(String, String)> = form_urlencoded::parse(query.as_bytes())
        .into_owned()
        .filter(|(name, _)| {
            !ignored
                .iter()
                .any(|ignored| ignored == name.split('[').next().unwrap_or(name))
        })
        .collect();
    if parameters.is_empty() {
        return String::new();
    }
    form_urlencoded::Serializer::new(String::new())
        .extend_pairs(parameters)
        .finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_tracking_parameters() {
        let ignored = ["utm_source".to_owned()];
        assert_eq!(normalized_query_string(Some("a=1&utm_source=x"), &ignored), "a=1");
        assert_eq!(normalized_query_string(Some("utm_source=x"), &ignored), "");
        assert_eq!(normalized_query_string(Some("a=1"), &[]), "a=1");
    }

    #[test]
    fn hashes_like_php_xxh128() {
        // hash('xxh128', '') in PHP.
        assert_eq!(
            format!("{:032x}", xxhash_rust::xxh3::xxh3_128(b"")),
            "99aa06d3014798d86001c324468d497f"
        );
    }
}
