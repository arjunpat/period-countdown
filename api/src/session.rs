//! Devices and the `periods_io` cookie that identifies them.
//!
//! Every browser that uses `/v4` gets a device: a row in `devices` with a
//! random id, and a cookie holding a token `{"device_id": "...", "iat": ...}`
//! signed with `JWT_SECRET` (HS256). Signing in links the device to a user.
//!
//! The tokens have no expiry: cookies issued years ago are still valid, and
//! must stay valid, or their owners are signed out. Changing `JWT_SECRET`
//! signs everyone out.
//!
//! The frontends read the cookie to tell whether they have a device, so it
//! can't be `HttpOnly`.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{
    body::Body,
    extract::{FromRequestParts, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    AppState,
    body::{self, JsonBody},
    db::NewDevice,
    error::AppError,
    response,
};

const COOKIE: &str = "periods_io";

/// About 15 years: effectively permanent.
const COOKIE_MAX_AGE: Duration = Duration::from_secs(473_000_000);

/// Signs and checks device tokens, and writes the cookie that holds them.
pub struct Sessions {
    encoding: EncodingKey,
    decoding: DecodingKey,
    validation: Validation,
    /// In production the cookie is shared by every periods.io subdomain and
    /// sent on cross-site requests (account.periods.io to api.periods.io).
    production: bool,
}

/// The device making a request, set by [`identify`].
#[derive(Debug, Clone)]
pub struct Device {
    pub id: String,
}

#[derive(Serialize)]
struct NewClaims<'a> {
    device_id: &'a str,
    iat: u64,
}

#[derive(Deserialize)]
struct Claims {
    device_id: String,
}

impl Sessions {
    /// # Panics
    ///
    /// If `secret` is empty.
    pub fn new(secret: &str, production: bool) -> Self {
        let mut validation = Validation::new(Algorithm::HS256);
        // Tokens may use any HMAC algorithm. They have no expiry, so no claim
        // is required; `exp` and `nbf` are checked only when present.
        validation.algorithms = vec![Algorithm::HS256, Algorithm::HS384, Algorithm::HS512];
        validation.required_spec_claims.clear();
        validation.validate_exp = true;
        validation.validate_nbf = true;
        validation.leeway = 0;
        validation.validate_aud = false;
        Self {
            encoding: EncodingKey::from_secret(secret.as_bytes()).expect("the secret is not empty"),
            decoding: DecodingKey::from_secret(secret.as_bytes()).expect("the secret is not empty"),
            validation,
            production,
        }
    }

    /// The device id in a valid token.
    pub fn device_id(&self, token: &str) -> Option<String> {
        jsonwebtoken::decode::<Claims>(token, &self.decoding, &self.validation)
            .ok()
            .map(|data| data.claims.device_id)
    }

    /// A new token for a device.
    pub fn token(&self, device_id: &str) -> String {
        let iat = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("the clock is after 1970")
            .as_secs();
        jsonwebtoken::encode(
            &Header::new(Algorithm::HS256),
            &NewClaims { device_id, iat },
            &self.encoding,
        )
        .expect("HMAC signing can't fail")
    }

    /// A `Set-Cookie` value storing `token`. The cookie is set again on every
    /// response, so its 15 years count from the last visit.
    fn set_cookie(&self, token: &str) -> Option<HeaderValue> {
        let expires = httpdate::fmt_http_date(SystemTime::now() + COOKIE_MAX_AGE);
        let max_age = COOKIE_MAX_AGE.as_secs();
        let cookie = if self.production {
            format!(
                "{COOKIE}={token}; Max-Age={max_age}; Domain=.periods.io; Path=/; \
                 Expires={expires}; Secure; SameSite=None"
            )
        } else {
            format!("{COOKIE}={token}; Max-Age={max_age}; Path=/; Expires={expires}")
        };
        HeaderValue::from_str(&cookie).ok()
    }
}

/// Middleware for `/v4`: identifies the requesting device, creating one if
/// needed, and makes the device and parsed body available to the handler.
///
/// A request with a valid cookie belongs to that cookie's device. Any other
/// request must describe the browser in its body, as `/v4/init` does:
/// `{"user_agent": "...", "platform": "MacIntel", "browser": ["chrome"]}`.
/// That creates a device and a new cookie. Otherwise the response is
/// `bad_token_and_body`.
pub async fn identify(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let (mut parts, body) = request.into_parts();
    let body = match body::read(&parts.headers, body).await {
        Ok(body) => body,
        Err(response) => return response,
    };

    let existing = cookie(&parts.headers, COOKIE).and_then(|token| {
        let device_id = state.sessions.device_id(token)?;
        Some((device_id, token.to_owned()))
    });
    let (device_id, token) = if let Some(existing) = existing {
        existing
    } else {
        let Some(new_device) = new_device(&body) else {
            return response::error("bad_token_and_body");
        };
        match state.db.create_device(&new_device).await {
            Ok(device_id) => {
                let token = state.sessions.token(&device_id);
                (device_id, token)
            }
            Err(error) => return AppError::from(error).into_response(),
        }
    };

    parts.extensions.insert(Device { id: device_id });
    parts.extensions.insert(body);
    let mut response = next.run(Request::from_parts(parts, Body::empty())).await;
    if let Some(cookie) = state.sessions.set_cookie(&token) {
        response.headers_mut().append(header::SET_COOKIE, cookie);
    }
    response
}

/// The browser description in a request body, if it has one.
fn new_device(body: &JsonBody) -> Option<NewDevice<'_>> {
    let text = |key| body.get(key).as_str().filter(|text| !text.is_empty());
    let Value::Array(browser) = body.get("browser") else {
        return None;
    };
    Some(NewDevice {
        user_agent: text("user_agent")?,
        platform: text("platform")?,
        browser: crate::js::join(browser),
    })
}

/// The first cookie named `name` in the request's `Cookie` headers, without
/// surrounding quotes.
fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| key.trim() == name)
        .map(|(_, value)| {
            let value = value.trim();
            value
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
                .unwrap_or(value)
        })
}

impl<S: Sync> FromRequestParts<S> for Device {
    type Rejection = Response;

    fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(parts.extensions.get::<Self>().cloned().ok_or_else(|| {
            tracing::error!("Device used on a route without the identify middleware");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "test-secret";

    /// A token as cookies issued since 2020 hold, made by the Node.js
    /// `jsonwebtoken` 8.5.1 library: `{"device_id":"VM6Ebar4YU","iat":1610000000}`,
    /// HS256, no expiry.
    const OLD_TOKEN: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJkZXZpY2VfaWQiOiJWTTZFYmFyNFlVIiwiaWF0IjoxNjEwMDAwMDAwfQ.dmXdvo9aDRXbjt1BqthCwf5pDW5Uv4nOForkdBdMyBM";

    #[test]
    fn accepts_existing_tokens_without_expiry() {
        let sessions = Sessions::new(SECRET, true);
        assert_eq!(sessions.device_id(OLD_TOKEN).as_deref(), Some("VM6Ebar4YU"));
    }

    #[test]
    fn rejects_tokens_signed_with_another_secret() {
        let sessions = Sessions::new("another-secret", true);
        assert_eq!(sessions.device_id(OLD_TOKEN), None);
        assert_eq!(sessions.device_id("not a token"), None);
        assert_eq!(sessions.device_id(""), None);
    }

    #[test]
    fn new_tokens_round_trip() {
        let sessions = Sessions::new(SECRET, true);
        let token = sessions.token("abcDEF1234");
        assert_eq!(sessions.device_id(&token).as_deref(), Some("abcDEF1234"));
    }

    #[test]
    fn production_cookie_spans_subdomains() {
        let cookie = Sessions::new(SECRET, true).set_cookie("tok").unwrap();
        let cookie = cookie.to_str().unwrap();
        assert!(cookie.starts_with(
            "periods_io=tok; Max-Age=473000000; Domain=.periods.io; Path=/; Expires="
        ));
        assert!(cookie.ends_with(" GMT; Secure; SameSite=None"));
        assert!(!cookie.contains("HttpOnly"));
    }

    #[test]
    fn development_cookie_is_host_only() {
        let cookie = Sessions::new(SECRET, false).set_cookie("tok").unwrap();
        let cookie = cookie.to_str().unwrap();
        assert!(cookie.starts_with("periods_io=tok; Max-Age=473000000; Path=/; Expires="));
        assert!(!cookie.contains("Domain") && !cookie.contains("Secure"));
    }

    #[test]
    fn finds_cookies() {
        let mut headers = HeaderMap::new();
        headers.append(header::COOKIE, "a=1; periods_io=first".parse().unwrap());
        headers.append(header::COOKIE, "periods_io=second".parse().unwrap());
        assert_eq!(cookie(&headers, "periods_io"), Some("first"));
        assert_eq!(cookie(&headers, "a"), Some("1"));
        assert_eq!(cookie(&headers, "b"), None);

        let mut quoted = HeaderMap::new();
        quoted.insert(header::COOKIE, "periods_io=\"tok\"".parse().unwrap());
        assert_eq!(cookie(&quoted, "periods_io"), Some("tok"));
    }
}
