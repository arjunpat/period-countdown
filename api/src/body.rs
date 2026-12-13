//! Request bodies.
//!
//! - Only `Content-Type: application/json` bodies are parsed; any other body
//!   reads as `{}`, as does an empty one.
//! - The top level must be an object or array.
//! - Bodies over 100 KB are refused.

use axum::{
    body::Body,
    extract::FromRequestParts,
    http::{HeaderMap, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
};
use serde_json::{Map, Value};

use crate::response;

/// Request bodies larger than this are refused.
pub const MAX_BYTES: usize = 100 * 1024;

/// The parsed JSON body of a `/v4` request, put in the request's extensions
/// by the device middleware (which needs it first).
#[derive(Debug, Clone)]
pub struct JsonBody(pub Value);

impl JsonBody {
    /// `body[key]`, or `null` when missing.
    pub fn get(&self, key: &str) -> &Value {
        self.0.get(key).unwrap_or(&Value::Null)
    }
}

impl<S: Sync> FromRequestParts<S> for JsonBody {
    type Rejection = Response;

    fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(parts.extensions.get::<Self>().cloned().ok_or_else(|| {
            tracing::error!("JsonBody used on a route without the device middleware");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }))
    }
}

/// Reads and parses a request body.
pub async fn read(headers: &HeaderMap, body: Body) -> Result<JsonBody, Response> {
    if !is_json(headers) {
        return Ok(JsonBody(Value::Object(Map::new())));
    }
    let bytes = axum::body::to_bytes(body, MAX_BYTES)
        .await
        .map_err(|_| response::error_with_status(StatusCode::PAYLOAD_TOO_LARGE, "too_large"))?;
    parse(&bytes)
        .map(JsonBody)
        .ok_or_else(|| response::error_with_status(StatusCode::BAD_REQUEST, "bad_json"))
}

fn parse(bytes: &[u8]) -> Option<Value> {
    let first = bytes.iter().find(|b| !b.is_ascii_whitespace());
    match first {
        None => Some(Value::Object(Map::new())),
        Some(b'{' | b'[') => serde_json::from_slice(bytes).ok(),
        Some(_) => None,
    }
}

fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|essence| essence.trim().eq_ignore_ascii_case("application/json"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn parses_objects_and_arrays_only() {
        assert_eq!(parse(br#" {"a": 1} "#), Some(json!({"a": 1})));
        assert_eq!(parse(b"[1]"), Some(json!([1])));
        assert_eq!(parse(b""), Some(json!({})));
        assert_eq!(parse(b"  \n"), Some(json!({})));
        assert_eq!(parse(b"\"text\""), None);
        assert_eq!(parse(b"5"), None);
        assert_eq!(parse(b"{oops"), None);
    }

    #[test]
    fn recognizes_json_content_types() {
        let with = |value: &'static str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::CONTENT_TYPE, value.parse().unwrap());
            is_json(&headers)
        };
        assert!(with("application/json"));
        assert!(with("application/json; charset=UTF-8"));
        assert!(with("Application/JSON"));
        assert!(!with("text/plain"));
        assert!(!with("application/x-www-form-urlencoded"));
        assert!(!is_json(&HeaderMap::new()));
    }
}
