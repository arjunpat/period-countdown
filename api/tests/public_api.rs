//! The endpoints that need no session.

mod support;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use timing_data::json;

use support::{TestResponse, app_without_database, dataset};

async fn send(router: Router, method: Method, uri: &str, origin: Option<&str>) -> TestResponse {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(origin) = origin {
        request = request.header(header::ORIGIN, origin);
    }
    support::send(&router, request.body(Body::empty()).unwrap()).await
}

fn production_app() -> Router {
    app_without_database()
}

async fn get(uri: &str) -> TestResponse {
    send(
        production_app(),
        Method::GET,
        uri,
        Some("https://periods.io"),
    )
    .await
}

#[tokio::test]
async fn school_documents_match_the_data_and_cache_headers() {
    let dataset = dataset();
    let mvhs = &dataset.get("mvhs").unwrap().data;

    let school = get("/school/mvhs").await;
    assert_eq!(school.status, StatusCode::OK);
    assert_eq!(school.body, json::school_json(mvhs));
    assert_eq!(
        school.header(header::CACHE_CONTROL),
        Some("public, max-age=43200")
    );
    assert_eq!(
        school.header(header::CONTENT_TYPE),
        Some("application/json; charset=utf-8")
    );

    let schedule = get("/schedule/mvhs").await;
    assert_eq!(schedule.body, json::schedule_json(mvhs));
    assert_eq!(
        schedule.header(header::CACHE_CONTROL),
        Some("public, max-age=900")
    );

    let periods = get("/periods/mvhs").await;
    assert_eq!(periods.body, json::periods_json(mvhs));
    assert_eq!(periods.header(header::CACHE_CONTROL), Some("max-age=43200"));

    let schools = get("/schools").await;
    assert_eq!(schools.body, json::schools_json(&dataset.schools));
    assert_eq!(schools.header(header::CACHE_CONTROL), Some("max-age=43200"));
}

#[tokio::test]
async fn school_aliases_are_served() {
    // lahs shares mvhs's data folder.
    assert_eq!(
        get("/school/lahs").await.body,
        get("/school/mvhs").await.body
    );
}

#[tokio::test]
async fn unknown_school_is_an_envelope_error_without_caching() {
    for uri in ["/school/nope", "/schedule/nope", "/periods/nope"] {
        let response = get(uri).await;
        assert_eq!(response.status, StatusCode::OK);
        assert_eq!(
            response.body,
            r#"{"success":false,"error":"missing_school"}"#
        );
        assert_eq!(response.header(header::CACHE_CONTROL), None);
    }
}

#[tokio::test]
async fn themes_are_sent_exactly() {
    // The exact bytes clients have always received, in index order.
    const THEMES: &str = r##"[{"n":"Yellow gradient","b":"linear-gradient(90deg, #fccb0b, #fc590b)","c":"rgba(70, 0, 70, 0.18)","t":"#000"},{"n":"Beach sunset","b":"linear-gradient(45deg, #d53369, #cbad6d)","c":"rgba(0, 0, 0, 0.16)","t":"#fff"},{"n":"Light blue gradient","b":"linear-gradient(45deg, #2980b9, #2c3e50)","c":"rgba(0, 0, 0, 0.24)","t":"#fff"},{"n":"Cotton candy gradient","b":"linear-gradient(45deg, #ACB6E5, #74ebd5)","c":"rgba(0, 0, 0, 0.1)","t":"#000"},{"n":"Pink-blue gradient","b":"linear-gradient(45deg, #FC5C7D, #6A82FB)","c":"rgba(0, 0, 0, 0.18)","t":"#000"},{"n":"Instagram gradient","b":"linear-gradient(45deg, #fcb045, #fd1d1d, #833ab4)","c":"rgba(0, 0, 0, 0.18)","t":"#ffffff"},{"n":"Twitch purple gradient","b":"linear-gradient(45deg, #6441A5, #2a0845)","c":"rgba(0, 0, 0, 0.18)","t":"#cfcfcf"},{"n":"Purple hint gradient","b":"linear-gradient(45deg, #fffcdc, #d9a7c7)","c":"rgba(0, 0, 0, 0.1)","t":"#000"},{"n":"Peach gradient","b":"linear-gradient(45deg, #fffbd5, #b20a2c)","c":"rgba(0, 0, 0, 0.18)","t":"#000"},{"n":"Netflix red gradient","b":"linear-gradient(45deg, #8e0e00, #1f1c18)","c":"rgba(0, 0, 0, 0.18)","t":"#cfcfcf"}]"##;
    let response = get("/themes").await;
    assert_eq!(response.body, THEMES);
    assert_eq!(
        response.header(header::CACHE_CONTROL),
        Some("max-age=43200")
    );
}

#[tokio::test]
async fn time_is_current_milliseconds() {
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let response = get("/time").await;
    let body: serde_json::Value = serde_json::from_str(&response.body).unwrap();
    assert_eq!(body["success"], true);
    let time = u128::from(body["data"].as_u64().unwrap());
    assert!(time >= before && time < before + 5_000);
    assert!(response.body.starts_with(r#"{"success":true,"data":"#));
}

#[tokio::test]
async fn unknown_paths_and_methods_get_not_found_envelope() {
    let not_found = r#"{"success":false,"error":"not_found"}"#;
    assert_eq!(get("/nope").await.body, not_found);
    let post = send(production_app(), Method::POST, "/time", None).await;
    assert_eq!(
        (post.status, post.body.as_str()),
        (StatusCode::OK, not_found)
    );
}

#[tokio::test]
async fn cross_origin_headers_for_allowed_origins_only() {
    let allowed = get("/time").await;
    assert_eq!(
        allowed.header(header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some("https://periods.io")
    );
    assert_eq!(
        allowed.header(header::ACCESS_CONTROL_ALLOW_CREDENTIALS),
        Some("true")
    );
    assert_eq!(
        allowed.header(header::ACCESS_CONTROL_ALLOW_METHODS),
        Some("GET,POST,PUT,DELETE,OPTIONS")
    );
    assert_eq!(
        allowed.header(header::ACCESS_CONTROL_ALLOW_HEADERS),
        Some("Content-Type,X-Requested-With")
    );
    assert_eq!(allowed.header(header::VARY), Some("Origin"));

    let other = send(
        production_app(),
        Method::GET,
        "/time",
        Some("https://evil.example"),
    )
    .await;
    assert_eq!(other.status, StatusCode::OK);
    assert_eq!(other.header(header::ACCESS_CONTROL_ALLOW_ORIGIN), None);
}

#[tokio::test]
async fn preflight_requests_are_answered_directly() {
    let response = send(
        production_app(),
        Method::OPTIONS,
        "/v4/update-preferences",
        Some("https://account.periods.io"),
    )
    .await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.body, "{}");
    assert_eq!(
        response.header(header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some("https://account.periods.io")
    );
}
