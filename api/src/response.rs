//! The response envelope shared by every endpoint.
//!
//! Responses are HTTP 200 with a JSON body, and clients check `success`
//! rather than the status code:
//!
//! - `{"success":true,"data":...}`
//! - `{"success":false,"error":"some_code"}`
//!
//! The exceptions are unreadable request bodies (400, 413) and internal
//! errors (500), which use the same envelope with an error status.

use axum::{
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// A JSON response from an already-serialized body.
pub fn json_body(body: String) -> Response {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json; charset=utf-8"),
        )],
        body,
    )
        .into_response()
}

/// A pre-serialized JSON body that browsers and proxies may cache.
pub fn cached_json_body(body: String, cache_control: &'static str) -> Response {
    let mut response = json_body(body);
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(cache_control),
    );
    response
}

/// For unknown paths: `{"success":false,"error":"not_found"}`.
pub async fn not_found() -> Response {
    error("not_found")
}

/// `{"success":true,"data":{}}`
pub fn ok() -> Response {
    success(serde_json::Map::new())
}

/// `{"success":true,"data":data}`
pub fn success(data: impl Serialize) -> Response {
    #[derive(Serialize)]
    struct Success<T> {
        success: bool,
        data: T,
    }
    envelope(&Success {
        success: true,
        data,
    })
}

/// `{"success":false,"error":error}`. `error` is usually a short code such as
/// `"not_found"`, but a few endpoints send structured details.
pub fn error(error: impl Serialize) -> Response {
    #[derive(Serialize)]
    struct Failure<T> {
        success: bool,
        error: T,
    }
    envelope(&Failure {
        success: false,
        error,
    })
}

/// [`error`], with a status other than 200.
pub fn error_with_status(status: StatusCode, error: impl Serialize) -> Response {
    let mut response = self::error(error);
    *response.status_mut() = status;
    response
}

fn envelope(value: &impl Serialize) -> Response {
    json_body(serde_json::to_string(value).expect("response values serialize to JSON"))
}
