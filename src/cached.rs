//! `CachedResponse`: a response as the cache stores it, in the format of PHP's `JsonSerializer`.

use indexmap::IndexMap;
use laravel::http::Response;
use serde::{Deserialize, Serialize};

/// A response with its body read into memory, stored as JSON in the format of PHP's
/// `JsonSerializer`: `{"type":"normal","status":200,"headers":{...},"content":"..."}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedResponse {
    /// `normal`, PHP's `ResponseType::Normal`.
    #[serde(rename = "type")]
    pub response_type: String,
    /// The status code.
    pub status: u16,
    /// The headers, lowercase, each with its values.
    pub headers: IndexMap<String, Vec<String>>,
    /// The body.
    pub content: String,
}

impl CachedResponse {
    /// Reads `response`'s body. Returns the cached form and the response to send on.
    ///
    /// # Errors
    ///
    /// Fails when the body can't be read.
    pub async fn read(response: Response) -> laravel::Result<(Self, Response)> {
        let (parts, body) = response.into_http().into_parts();
        let bytes = axum::body::to_bytes(body, usize::MAX)
            .await
            .map_err(|error| laravel::Error::msg(error.to_string()))?;

        let mut headers: IndexMap<String, Vec<String>> = IndexMap::new();
        for (name, value) in &parts.headers {
            headers
                .entry(name.as_str().to_owned())
                .or_default()
                .push(String::from_utf8_lossy(value.as_bytes()).into_owned());
        }
        let cached = Self {
            response_type: "normal".to_owned(),
            status: parts.status.as_u16(),
            headers,
            content: String::from_utf8_lossy(&bytes).into_owned(),
        };
        let response = Response::from_http(http::Response::from_parts(parts, axum::body::Body::from(bytes)));
        Ok((cached, response))
    }

    /// The first value of a header, by its lowercase name.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_lowercase())
            .and_then(|values| values.first())
            .map(String::as_str)
    }

    /// Sets a header, replacing its values.
    pub fn set_header(&mut self, name: &str, value: impl Into<String>) {
        self.headers.insert(name.to_lowercase(), vec![value.into()]);
    }

    /// Removes a header.
    pub fn remove_header(&mut self, name: &str) {
        self.headers.shift_remove(&name.to_lowercase());
    }

    /// The response to send.
    pub fn to_response(&self) -> Response {
        let mut builder = http::Response::builder().status(self.status);
        for (name, values) in &self.headers {
            for value in values {
                builder = builder.header(name.as_str(), value.as_str());
            }
        }
        let response = builder
            .body(axum::body::Body::from(self.content.clone()))
            .unwrap_or_else(|_| http::Response::new(axum::body::Body::from(self.content.clone())));
        Response::from_http(response)
    }
}
