//! Cross-origin headers for the frontends on other subdomains.
//!
//! The frontends (periods.io, account.periods.io) call api.periods.io with
//! cookies, so responses must name the caller's origin and allow credentials.
//! Only those sites are named, so other websites can't read a signed-in
//! visitor's account data.

use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::{HeaderValue, Method, header},
    middleware::Next,
    response::Response,
};

use crate::response;

/// Origins allowed to make credentialed requests.
#[derive(Debug, Clone)]
pub struct AllowedOrigins {
    exact: Vec<HeaderValue>,
    /// Allow `http://localhost` and `http://127.0.0.1` on any port, for development.
    local: bool,
}

impl AllowedOrigins {
    pub fn production() -> Self {
        Self {
            exact: [
                "https://periods.io",
                "https://www.periods.io",
                "https://account.periods.io",
            ]
            .into_iter()
            .map(HeaderValue::from_static)
            .collect(),
            local: false,
        }
    }

    pub fn development() -> Self {
        Self {
            exact: Vec::new(),
            local: true,
        }
    }

    fn allows(&self, origin: &HeaderValue) -> bool {
        if self.exact.contains(origin) {
            return true;
        }
        let Ok(origin) = origin.to_str() else {
            return false;
        };
        self.local
            && ["http://localhost", "http://127.0.0.1"].iter().any(|host| {
                origin
                    .strip_prefix(host)
                    .is_some_and(|rest| rest.is_empty() || is_port_suffix(rest))
            })
    }
}

/// `:` followed by digits.
fn is_port_suffix(text: &str) -> bool {
    text.strip_prefix(':')
        .is_some_and(|port| !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()))
}

/// Adds the cross-origin headers to every response, and answers preflight
/// (`OPTIONS`) requests directly.
pub async fn headers(
    State(origins): State<Arc<AllowedOrigins>>,
    request: Request,
    next: Next,
) -> Response {
    let allowed_origin = request
        .headers()
        .get(header::ORIGIN)
        .filter(|origin| origins.allows(origin))
        .cloned();

    let mut response = if request.method() == Method::OPTIONS {
        response::json_body("{}".to_owned())
    } else {
        next.run(request).await
    };

    let headers = response.headers_mut();
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET,POST,PUT,DELETE,OPTIONS"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Content-Type,X-Requested-With"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
        HeaderValue::from_static("true"),
    );
    // Responses differ by origin, so caches must key on it.
    headers.append(header::VARY, HeaderValue::from_static("Origin"));
    if let Some(origin) = allowed_origin {
        headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allows(origins: &AllowedOrigins, origin: &str) -> bool {
        origins.allows(&HeaderValue::from_str(origin).unwrap())
    }

    #[test]
    fn production_allows_only_periods_io_sites() {
        let origins = AllowedOrigins::production();
        assert!(allows(&origins, "https://periods.io"));
        assert!(allows(&origins, "https://account.periods.io"));
        assert!(!allows(&origins, "http://periods.io"));
        assert!(!allows(&origins, "https://periods.io.evil.com"));
        assert!(!allows(&origins, "https://evil.com"));
        assert!(!allows(&origins, "http://localhost:8080"));
    }

    #[test]
    fn development_allows_local_ports() {
        let origins = AllowedOrigins::development();
        assert!(allows(&origins, "http://localhost:8080"));
        assert!(allows(&origins, "http://127.0.0.1:8082"));
        assert!(allows(&origins, "http://localhost"));
        assert!(!allows(&origins, "http://localhost.evil.com"));
        assert!(!allows(&origins, "http://localhost:80x"));
        assert!(!allows(&origins, "https://periods.io"));
    }
}
