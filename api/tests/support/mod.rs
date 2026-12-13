//! Helpers shared by the integration tests.

#![allow(dead_code, clippy::missing_panics_doc)]

use std::path::Path;

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
    routing::get,
};
use http_body_util::BodyExt;
use periods_api::{AllowedOrigins, AppState, Settings, app, db::Db};
use serde_json::Value;
use timing_data::Dataset;
use tower::ServiceExt;

pub const JWT_SECRET: &str = "test-secret";
pub const ADMIN: &str = "admin@example.com";

pub fn dataset() -> Dataset {
    Dataset::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../timing-data/data")).unwrap()
}

/// The app in production mode, using `db` and checking sign-in tokens at
/// `google_userinfo_url`.
pub fn production_app(db: Db, google_userinfo_url: String) -> Router {
    let settings = Settings {
        jwt_secret: JWT_SECRET.to_owned(),
        production: true,
        admin_emails: vec![ADMIN.to_owned()],
        google_userinfo_url,
    };
    app(
        AppState::new(&dataset(), db, settings),
        AllowedOrigins::production(),
    )
}

/// The app with a database it never connects to, for endpoints that don't
/// use one.
pub fn app_without_database() -> Router {
    let config = periods_api::config::DatabaseConfig {
        host: "127.0.0.1".to_owned(),
        port: 1,
        user: "nobody".to_owned(),
        password: String::new(),
        name: "none".to_owned(),
    };
    production_app(Db::connect_lazy(&config), "http://127.0.0.1:1/".to_owned())
}

/// The names of the accounts `accented:<email>` and `worldwide:<email>`
/// tokens sign in to: Western European text, which every character set
/// MySQL uses holds, and text that needs utf8mb4.
pub const ACCENTED_NAME: (&str, &str) = ("Zoë", "O’Brien");
pub const WORLDWIDE_NAME: (&str, &str) = ("张伟", "Müller 😀");

/// A stand-in for Google's userinfo endpoint. Tokens: `user:<email>` (a
/// verified account named Test Person), `accented:<email>` and
/// `worldwide:<email>` (named [`ACCENTED_NAME`] and [`WORLDWIDE_NAME`]),
/// `unverified:<email>`, `broken` (a non-JSON error
/// page); anything else is rejected as Google rejects bad tokens. Returns
/// its URL.
pub async fn fake_google() -> String {
    async fn userinfo(headers: HeaderMap) -> (StatusCode, String) {
        let token = headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .unwrap_or_default();
        let profile = |email: &str, verified: bool, (given_name, family_name): (&str, &str)| {
            serde_json::json!({
                "sub": "1234", "email": email, "email_verified": verified,
                "given_name": given_name, "family_name": family_name,
                "picture": "https://example.com/photo.png",
            })
            .to_string()
        };
        let test_person = ("Test", "Person");
        match token.split_once(':') {
            Some(("user", email)) => (StatusCode::OK, profile(email, true, test_person)),
            Some(("accented", email)) => (StatusCode::OK, profile(email, true, ACCENTED_NAME)),
            Some(("worldwide", email)) => (StatusCode::OK, profile(email, true, WORLDWIDE_NAME)),
            Some(("unverified", email)) => (StatusCode::OK, profile(email, false, test_person)),
            _ if token == "broken" => (StatusCode::BAD_GATEWAY, "<html>oops</html>".to_owned()),
            _ => (
                StatusCode::UNAUTHORIZED,
                r#"{"error":"invalid_request","error_description":"Invalid Credentials"}"#
                    .to_owned(),
            ),
        }
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = Router::new().route("/userinfo", get(userinfo));
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    format!("http://{address}/userinfo")
}

#[derive(Debug)]
pub struct TestResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: String,
}

impl TestResponse {
    pub fn header(&self, name: header::HeaderName) -> Option<&str> {
        self.headers.get(name).map(|value| value.to_str().unwrap())
    }

    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap()
    }

    /// The token in the response's `periods_io` cookie, if it sets one.
    pub fn cookie_token(&self) -> Option<String> {
        let cookie = self.header(header::SET_COOKIE)?;
        let (_, rest) = cookie.split_once("periods_io=")?;
        Some(rest.split(';').next().unwrap().to_owned())
    }
}

/// Sends one request.
pub async fn send(router: &Router, request: Request<Body>) -> TestResponse {
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    TestResponse {
        status,
        headers,
        body: String::from_utf8(bytes.to_vec()).unwrap(),
    }
}

/// A browser: sends JSON requests from periods.io and keeps the cookie.
pub struct Browser {
    pub router: Router,
    pub token: Option<String>,
}

impl Browser {
    pub fn new(router: &Router) -> Self {
        Self {
            router: router.clone(),
            token: None,
        }
    }

    /// A browser that has called `/v4/init`.
    pub async fn initialized(router: &Router) -> Self {
        let mut browser = Self::new(router);
        let response = browser.post("/v4/init", &init_body()).await;
        assert_eq!(response.json()["success"], true, "{}", response.body);
        browser
    }

    pub async fn get(&mut self, uri: &str) -> TestResponse {
        self.send(Method::GET, uri, None).await
    }

    pub async fn post(&mut self, uri: &str, body: &Value) -> TestResponse {
        self.send(Method::POST, uri, Some(body)).await
    }

    async fn send(&mut self, method: Method, uri: &str, body: Option<&Value>) -> TestResponse {
        let mut request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::ORIGIN, "https://periods.io");
        if let Some(token) = &self.token {
            request = request.header(header::COOKIE, format!("periods_io={token}"));
        }
        let request = match body {
            Some(body) => request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        };
        let response = send(&self.router, request.unwrap()).await;
        if let Some(token) = response.cookie_token() {
            self.token = Some(token);
        }
        response
    }

    pub async fn sign_in(&mut self, email: &str) {
        let response = self
            .post(
                "/v4/login",
                &serde_json::json!({ "google_token": format!("user:{email}") }),
            )
            .await;
        assert_eq!(response.body, r#"{"success":true,"data":{}}"#);
    }
}

/// What a browser sends to `/v4/init`.
pub fn init_body() -> Value {
    serde_json::json!({
        "user_agent": "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)",
        "platform": "MacIntel",
        "browser": ["chrome"],
    })
}
