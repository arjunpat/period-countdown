//! The `/v4` endpoints, against a real MySQL database.
//!
//! Each test gets its own empty database on the server named by
//! `DATABASE_URL` (for example `mysql://root@localhost:3306`).

mod support;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use periods_api::db::Db;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use support::{
    ACCENTED_NAME, ADMIN, Browser, JWT_SECRET, WORLDWIDE_NAME, fake_google, init_body,
    production_app, send,
};

/// The server's own connection to a test database, set up as in production.
async fn connect(pool: &MySqlPool) -> Db {
    Db::connect_with((*pool.connect_options()).clone())
        .await
        .unwrap()
}

async fn setup(pool: MySqlPool) -> (Router, MySqlPool) {
    let db = connect(&pool).await;
    db.create_schema().await.unwrap();
    (production_app(db, fake_google().await), pool)
}

/// A token as cookies have held since 2020, made by the Node.js
/// `jsonwebtoken` 8.5.1 library with the secret `test-secret`:
/// `{"device_id":"VM6Ebar4YU","iat":1610000000}`, HS256, no expiry.
const OLD_TOKEN: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJkZXZpY2VfaWQiOiJWTTZFYmFyNFlVIiwiaWF0IjoxNjEwMDAwMDAwfQ.dmXdvo9aDRXbjt1BqthCwf5pDW5Uv4nOForkdBdMyBM";

const OK: &str = r#"{"success":true,"data":{}}"#;

fn error(code: &str) -> String {
    format!(r#"{{"success":false,"error":"{code}"}}"#)
}

async fn count(pool: &MySqlPool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(pool)
        .await
        .unwrap()
}

// Devices and cookies

#[sqlx::test]
async fn init_creates_a_device_and_cookie(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let mut browser = Browser::new(&app);
    let response = browser.post("/v4/init", &init_body()).await;
    assert_eq!(response.body, OK);
    assert_eq!(
        response.header(header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some("https://periods.io")
    );

    let cookie = response.header(header::SET_COOKIE).unwrap();
    assert!(cookie.contains("; Max-Age=473000000; Domain=.periods.io; Path=/; Expires="));
    assert!(cookie.ends_with("; Secure; SameSite=None"));

    let (id, platform, browser_names, user_agent, registered_to): (
        String,
        String,
        String,
        String,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT device_id, platform, browser, user_agent, registered_to FROM devices",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(id.len(), 10);
    assert_eq!(
        (platform.as_str(), browser_names.as_str(), registered_to),
        ("MacIntel", "chrome", None)
    );
    assert!(user_agent.starts_with("Mozilla/5.0"));

    // Later requests keep the device, and the same cookie is set again.
    let token = browser.token.clone();
    let again = browser.post("/v4/init", &init_body()).await;
    assert_eq!(again.cookie_token(), token);
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM devices").await, 1);
}

#[sqlx::test]
async fn requests_without_a_device_must_describe_the_browser(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    for body in [
        json!({}),
        json!({"user_agent": "UA", "platform": "MacIntel"}),
        json!({"user_agent": "UA", "platform": "", "browser": []}),
        json!({"user_agent": "UA", "platform": "MacIntel", "browser": "chrome"}),
    ] {
        let response = Browser::new(&app).post("/v4/init", &body).await;
        assert_eq!(response.body, error("bad_token_and_body"), "{body}");
        assert_eq!(response.header(header::SET_COOKIE), None);
    }
    let response = Browser::new(&app).get("/v4/account").await;
    assert_eq!(response.body, error("bad_token_and_body"));
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM devices").await, 0);

    // An invalid cookie counts as none.
    let mut browser = Browser::new(&app);
    browser.token = Some("not-a-token".to_owned());
    assert_eq!(
        browser.get("/v4/account").await.body,
        error("bad_token_and_body")
    );
    let response = browser.post("/v4/init", &init_body()).await;
    assert_eq!(response.body, OK);
    assert_ne!(browser.token.as_deref(), Some("not-a-token"));
}

#[sqlx::test]
async fn existing_cookies_keep_working(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    sqlx::query("INSERT INTO devices (device_id, time, registered_to) VALUES ('VM6Ebar4YU', 1, 'old@example.com')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO users (email, time, first_name, school, theme) VALUES ('old@example.com', 1, 'Old', 'mvhs', 2)")
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(
        JWT_SECRET, "test-secret",
        "OLD_TOKEN is signed with this secret"
    );
    let mut browser = Browser::new(&app);
    browser.token = Some(OLD_TOKEN.to_owned());
    let response = browser.get("/v4/account").await;
    assert_eq!(response.json()["data"]["email"], "old@example.com");
    assert_eq!(response.json()["data"]["theme"]["theme"], 2);
    assert_eq!(response.cookie_token().as_deref(), Some(OLD_TOKEN));
}

#[sqlx::test]
async fn unknown_v4_paths(pool: MySqlPool) {
    let (app, _) = setup(pool).await;
    assert_eq!(
        Browser::new(&app).get("/v4/nothing").await.body,
        error("bad_token_and_body")
    );
    let mut browser = Browser::initialized(&app).await;
    assert_eq!(browser.get("/v4/nothing").await.body, error("not_found"));
    assert_eq!(browser.get("/v4/init").await.body, error("not_found"));
}

#[sqlx::test]
async fn bodies_are_read_like_json_requests(pool: MySqlPool) {
    let (app, _) = setup(pool).await;
    let request = |content_type: &str, body: &str| {
        Request::post("/v4/init")
            .header(header::CONTENT_TYPE, content_type)
            .body(Body::from(body.to_owned()))
            .unwrap()
    };
    let bad = send(&app, request("application/json", "{oops")).await;
    assert_eq!(
        (bad.status, bad.body),
        (StatusCode::BAD_REQUEST, error("bad_json"))
    );

    // Other content types read as `{}`.
    let text = send(&app, request("text/plain", &init_body().to_string())).await;
    assert_eq!(text.body, error("bad_token_and_body"));

    let charset = send(
        &app,
        request("application/json; charset=UTF-8", &init_body().to_string()),
    )
    .await;
    assert_eq!(charset.body, OK);

    let huge = format!(r#"{{"x":"{}"}}"#, "a".repeat(200 * 1024));
    let too_large = send(&app, request("application/json", &huge)).await;
    assert_eq!(too_large.status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[sqlx::test]
async fn long_device_descriptions_are_cut_to_fit(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let body = json!({"user_agent": "é".repeat(300), "platform": "p".repeat(40), "browser": vec!["chrome"; 10]});
    assert_eq!(Browser::new(&app).post("/v4/init", &body).await.body, OK);
    let (platform, browser, user_agent): (String, String, String) =
        sqlx::query_as("SELECT platform, browser, user_agent FROM devices")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(platform.len(), 30);
    assert_eq!(browser.chars().count(), 30);
    assert_eq!(
        user_agent.chars().count(),
        127,
        "255 bytes of 2-byte characters"
    );
}

/// Text in any alphabet, and emoji, is kept as sent: the tables are utf8mb4,
/// as JSON columns always are.
#[sqlx::test]
async fn text_in_any_alphabet_is_kept(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let text = |sql: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, String>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };

    // Western European text, everywhere.
    let mut browser = Browser::initialized(&app).await;
    let login = json!({"google_token": "accented:zoe@example.com"});
    assert_eq!(browser.post("/v4/login", &login).await.body, OK);
    let account = browser.get("/v4/account").await.json();
    assert_eq!(account["data"]["first_name"], ACCENTED_NAME.0);
    assert_eq!(account["data"]["last_name"], ACCENTED_NAME.1);
    let mut view = page_view();
    view["user_period"] = json!("Período 1 – Álgebra");
    assert_eq!(browser.post("/v4/thanks", &view).await.body, OK);
    assert_eq!(
        text("SELECT user_period FROM hits").await,
        "Período 1 – Álgebra"
    );

    // Anything, in JSON columns.
    let preferences =
        json!({"theme": 0, "school": "mvhs", "period_names": {"Period 1": "数学 📐"}, "rooms": {}});
    assert_eq!(
        browser
            .post("/v4/update-preferences", &preferences)
            .await
            .body,
        OK
    );
    let account = browser.get("/v4/account").await.json();
    assert_eq!(account["data"]["period_names"]["Period 1"], "数学 📐");

    // Other alphabets and emoji.
    let mut init = init_body();
    init["user_agent"] = json!("Mozilla/5.0 (日本語)");
    let mut view = page_view();
    view["user_period"] = json!("数学 📐");
    let responses = [
        Browser::new(&app).post("/v4/init", &init).await.body,
        browser
            .post(
                "/v4/login",
                &json!({"google_token": "worldwide:wei@example.com"}),
            )
            .await
            .body,
        browser.post("/v4/thanks", &view).await.body,
        browser
            .post("/v4/error", &json!({"message": "失败 😀"}))
            .await
            .body,
    ];
    assert_eq!(responses, [(); 4].map(|()| OK.to_owned()));
    assert_eq!(
        text("SELECT user_agent FROM devices ORDER BY time DESC LIMIT 1").await,
        "Mozilla/5.0 (日本語)"
    );
    let account = browser.get("/v4/account").await.json();
    assert_eq!(account["data"]["first_name"], WORLDWIDE_NAME.0);
    assert_eq!(account["data"]["last_name"], WORLDWIDE_NAME.1);
    assert_eq!(
        text("SELECT user_period FROM hits ORDER BY time DESC LIMIT 1").await,
        "数学 📐"
    );
    assert_eq!(
        text("SELECT error FROM errors").await,
        r#"{"message":"失败 😀"}"#
    );
}

// Accounts

#[sqlx::test]
async fn sign_in_and_out(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let mut browser = Browser::initialized(&app).await;
    assert_eq!(
        browser.get("/v4/account").await.body,
        r#"{"success":false,"error":404}"#
    );

    browser.sign_in("ada@example.com").await;
    let account = browser.get("/v4/account").await;
    assert_eq!(
        account.body,
        json!({"success": true, "data": {
            "email": "ada@example.com",
            "profile_pic": "https://example.com/photo.png",
            "first_name": "Test",
            "last_name": "Person",
            "theme": {"theme": 0, "n": "Yellow gradient", "b": "linear-gradient(90deg, #fccb0b, #fc590b)", "c": "rgba(70, 0, 70, 0.18)", "t": "#000"},
            "school": "mvhs",
            "period_names": {},
            "rooms": {},
        }})
        .to_string()
    );
    let registered: Option<String> = sqlx::query_scalar("SELECT registered_to FROM devices")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(registered.as_deref(), Some("ada@example.com"));

    assert_eq!(browser.post("/v4/logout", &json!({})).await.body, OK);
    assert_eq!(
        browser.get("/v4/account").await.body,
        r#"{"success":false,"error":404}"#
    );
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM users").await, 1);
}

#[sqlx::test]
async fn admins_are_marked(pool: MySqlPool) {
    let (app, _) = setup(pool).await;
    let mut browser = Browser::initialized(&app).await;
    browser.sign_in(ADMIN).await;
    assert_eq!(
        browser.get("/v4/account").await.json()["data"]["admin"],
        true
    );
}

#[sqlx::test]
async fn sign_in_needs_a_token_google_accepts(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let mut browser = Browser::initialized(&app).await;
    for body in [
        json!({}),
        json!({"google_token": 5}),
        json!({"google_token": "expired"}),
        json!({"google_token": "unverified:ada@example.com"}),
    ] {
        assert_eq!(
            browser.post("/v4/login", &body).await.body,
            error("bad_token"),
            "{body}"
        );
    }
    let broken = browser
        .post("/v4/login", &json!({"google_token": "broken"}))
        .await;
    assert_eq!(
        (broken.status, broken.body),
        (StatusCode::INTERNAL_SERVER_ERROR, error("server_error"))
    );
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM users").await, 0);
}

#[sqlx::test]
async fn signing_in_again_refreshes_the_profile(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    sqlx::query("INSERT INTO users (email, time, first_name, school) VALUES ('ada@example.com', 1, 'Old name', 'mvhs')")
        .execute(&pool)
        .await
        .unwrap();
    let mut browser = Browser::initialized(&app).await;
    browser.sign_in("ada@example.com").await;
    let (time, first_name, school): (u64, String, String) =
        sqlx::query_as("SELECT time, first_name, school FROM users")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        (time, first_name.as_str(), school.as_str()),
        (1, "Test", "mvhs")
    );
}

#[sqlx::test]
async fn saved_preferences_show_in_the_account(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let mut browser = Browser::initialized(&app).await;
    browser.sign_in("ada@example.com").await;
    let preferences = json!({
        "theme": 9,
        "school": "lahs",
        "period_names": {"Period 2": "Math", "Period 1": "English 📚"},
        "rooms": {
            "Period 1": {"type": "url", "url": "https://meet.example.com/a"},
            "Period 2": {"type": "room", "url": "https://meet.example.com/b"},
            "Period 3": {"type": "url"},
            "Period 4": null,
            "Period 5": {"type": "url", "url": "https://meet.example.com/c", "extra": 1},
        },
    });
    assert_eq!(
        browser
            .post("/v4/update-preferences", &preferences)
            .await
            .body,
        OK
    );

    let account = browser.get("/v4/account").await.json();
    let data = &account["data"];
    assert_eq!(data["theme"]["theme"], 9);
    assert_eq!(data["theme"]["n"], "Netflix red gradient");
    assert_eq!(data["school"], "lahs");
    assert_eq!(
        data["period_names"],
        json!({"Period 1": "English 📚", "Period 2": "Math"})
    );
    // Only meeting links are kept.
    assert_eq!(
        data["rooms"],
        json!({
            "Period 1": {"type": "url", "url": "https://meet.example.com/a"},
            "Period 5": {"type": "url", "url": "https://meet.example.com/c"},
        })
    );

    // Saves within five minutes count as one event.
    assert_eq!(
        browser
            .post("/v4/update-preferences", &preferences)
            .await
            .body,
        OK
    );
    let events: Vec<(String, String, String)> =
        sqlx::query_as("SELECT email, event, item_id FROM events")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(
        (events[0].0.as_str(), events[0].1.as_str()),
        ("ada@example.com", "upt_pref")
    );
}

#[sqlx::test]
async fn invalid_preferences_are_refused(pool: MySqlPool) {
    let (app, _) = setup(pool).await;
    let mut browser = Browser::initialized(&app).await;
    let valid = json!({"theme": 1, "school": "mvhs", "period_names": {}, "rooms": {}});
    // Checked before whether the device is signed in.
    assert_eq!(
        browser.post("/v4/update-preferences", &valid).await.body,
        error("not_logged_in")
    );

    browser.sign_in("ada@example.com").await;
    let too_many: serde_json::Map<String, Value> = (0..21)
        .map(|i| (format!("Period {i}"), json!("x")))
        .collect();
    for patch in [
        json!({"theme": 10}),
        json!({"theme": -1}),
        json!({"theme": "1"}),
        json!({"school": "nowhere"}),
        json!({"school": "schools"}),
        json!({"period_names": null}),
        json!({"period_names": too_many}),
        json!({"period_names": {"Period 1": "x".repeat(41)}}),
        json!({"period_names": {"x".repeat(41): "Math"}}),
        json!({"period_names": {"Period 1": 5}}),
    ] {
        let mut body = valid.clone();
        for (key, value) in patch.as_object().unwrap() {
            body[key] = value.clone();
        }
        let response = browser.post("/v4/update-preferences", &body).await;
        assert_eq!(response.body, error("bad_data"), "{patch}");
    }
    let forty =
        json!({"period_names": {"Period 1": "📚".repeat(20)}, "theme": 0, "school": "mvhs"});
    assert_eq!(
        browser.post("/v4/update-preferences", &forty).await.body,
        OK
    );
}

#[sqlx::test]
async fn saved_themes_and_schools_that_no_longer_exist_fall_back(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let mut browser = Browser::initialized(&app).await;
    browser.sign_in("ada@example.com").await;
    sqlx::query(
        "UPDATE users SET theme = 10, school = 'closed', period_names = 'null', rooms = NULL",
    )
    .execute(&pool)
    .await
    .unwrap();
    let account = browser.get("/v4/account").await.json();
    assert_eq!(account["data"]["theme"]["theme"], 0);
    assert_eq!(account["data"]["school"], "mvhs");
    assert_eq!(account["data"]["period_names"], json!({}));
    assert_eq!(account["data"]["rooms"], json!({}));
}

// Analytics

type HitRow = (
    String,
    Option<String>,
    String,
    Option<u16>,
    Option<u16>,
    Option<u8>,
    Option<String>,
    Option<u64>,
);

fn page_view() -> Value {
    json!({
        "pathname": "/", "referrer": "https://www.google.com/", "school": "mvhs",
        "version": "4.2.2", "period": "Period 1",
        "dns": 0, "dc": 1371, "pc": 1774, "rt": 233, "ttfb": 392, "tti": 1062,
        "user_theme": 3, "user_period": "Math",
    })
}

#[sqlx::test]
async fn page_views_are_recorded(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let mut browser = Browser::initialized(&app).await;
    assert_eq!(browser.post("/v4/thanks", &page_view()).await.body, OK);

    let mut long = page_view();
    long["referrer"] = json!(format!(
        "https://www.google.com/search?q={}",
        "a".repeat(200)
    ));
    long["dc"] = json!(70000);
    long["user_theme"] = json!(0);
    assert_eq!(browser.post("/v4/thanks", &long).await.body, OK);

    let rows: Vec<HitRow> = sqlx::query_as(
        "SELECT pathname, ip, referrer, dc, pc, user_theme, user_period, leave_time FROM hits ORDER BY time",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].2, "https://www.google.com/");
    assert_eq!(
        (rows[0].3, rows[0].4, rows[0].5),
        (Some(1371), Some(1774), Some(3))
    );
    assert_eq!(rows[0].6.as_deref(), Some("Math"));
    assert_eq!(rows[1].2.chars().count(), 100);
    assert_eq!((rows[1].3, rows[1].5), (None, None));

    // Leaving marks the latest page view.
    assert_eq!(browser.post("/v4/thanks-again", &json!({})).await.body, OK);
    let left: Vec<Option<u64>> = sqlx::query_scalar("SELECT leave_time FROM hits ORDER BY time")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(left[0].is_none() && left[1].is_some());
}

#[sqlx::test]
async fn page_views_record_the_forwarded_address(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let browser = Browser::initialized(&app).await;
    let request = Request::post("/v4/thanks")
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::COOKIE,
            format!("periods_io={}", browser.token.unwrap()),
        )
        .header("x-forwarded-for", "203.0.113.7")
        .body(Body::from(page_view().to_string()))
        .unwrap();
    assert_eq!(send(&app, request).await.body, OK);
    let ip: Option<String> = sqlx::query_scalar("SELECT ip FROM hits")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(ip.as_deref(), Some("203.0.113.7"));
}

#[sqlx::test]
async fn invalid_page_views_are_described(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let mut browser = Browser::initialized(&app).await;
    let mut view = page_view();
    view["dc"] = json!(1.5);
    view.as_object_mut().unwrap().remove("period");
    assert_eq!(
        browser.post("/v4/thanks", &view).await.body,
        r#"{"success":false,"error":{"params":{"period":{"issue":"Invalid value"},"dc":{"value_sent":1.5,"issue":"Invalid value"}}}}"#
    );
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM hits").await, 0);
}

#[sqlx::test]
async fn page_views_in_the_same_millisecond_are_all_kept(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let browser = Browser::initialized(&app).await;
    let requests = (0..20).map(|_| {
        let mut browser = Browser {
            router: app.clone(),
            token: browser.token.clone(),
        };
        async move { browser.post("/v4/thanks", &page_view()).await.body }
    });
    let tasks: Vec<_> = requests.map(tokio::spawn).collect();
    for task in tasks {
        assert_eq!(task.await.unwrap(), OK);
    }
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM hits").await, 20);
}

#[sqlx::test]
async fn error_reports_are_stored(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let mut browser = Browser::initialized(&app).await;
    let report = json!({"error": "analytics", "res": {"success": false}});
    assert_eq!(browser.post("/v4/error", &report).await.body, OK);
    let stored: String = sqlx::query_scalar("SELECT error FROM errors")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored, r#"{"error":"analytics","res":{"success":false}}"#);

    let long = json!({"stack": "x".repeat(4000)});
    assert_eq!(
        browser.post("/v4/error", &long).await.body,
        r#"{"success":true,"data":"error_too_long"}"#
    );
    assert_eq!(count(&pool, "SELECT COUNT(*) FROM errors").await, 1);
}

#[sqlx::test]
async fn notifications_are_turned_on_once(pool: MySqlPool) {
    let (app, pool) = setup(pool).await;
    let mut browser = Browser::initialized(&app).await;
    assert_eq!(browser.post("/v4/notif-on", &json!({})).await.body, OK);
    assert_eq!(
        browser.post("/v4/notif-on", &json!({})).await.body,
        error("already_on")
    );
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM events WHERE event = 'notif_on'"
        )
        .await,
        1
    );
}

// Admin

#[sqlx::test]
async fn admin_reports_are_for_admins_only(pool: MySqlPool) {
    let (app, _) = setup(pool).await;
    let mut visitor = Browser::initialized(&app).await;
    assert_eq!(
        visitor.get("/v4/admin/analytics?from=0&to=1").await.body,
        error("admin_only")
    );
    visitor.sign_in("ada@example.com").await;
    assert_eq!(
        visitor.get("/v4/admin/analytics?from=0&to=1").await.body,
        error("admin_only")
    );
    assert_eq!(
        visitor.get("/v4/admin/nothing").await.body,
        error("admin_only")
    );

    let mut admin = Browser::initialized(&app).await;
    admin.sign_in(ADMIN).await;
    assert_eq!(
        admin.get("/v4/admin/nothing").await.body,
        error("not_found")
    );
    assert_eq!(
        admin
            .get("/v4/admin/bucket/devices?from=0&to=10&buckets=1")
            .await
            .body,
        error("not_allowed")
    );
    for query in [
        "",
        "?from=0&to=10",
        "?from=0&to=10&buckets=0",
        "?from=10&to=0&buckets=1",
        "?from=0&to=10&buckets=50",
    ] {
        let response = admin.get(&format!("/v4/admin/bucket/hits{query}")).await;
        assert_eq!(response.body, error("bad_data"), "{query}");
    }
    assert_eq!(
        admin.get("/v4/admin/analytics?from=x&to=1").await.body,
        error("bad_data")
    );
}

#[sqlx::test]
async fn admin_reports_summarize_usage(pool: MySqlPool) {
    let (app, _) = setup(pool).await;
    let mut admin = Browser::initialized(&app).await;
    admin.sign_in(ADMIN).await;
    let mut visitor = Browser::initialized(&app).await;
    visitor.sign_in("ada@example.com").await;
    visitor
        .post("/v4/update-preferences", &json!({"theme": 3, "school": "mvhs", "period_names": {"Period 1": "Math"}, "rooms": {}}))
        .await;
    for dc in [1371, 1371, 1372] {
        let mut view = page_view();
        view["dc"] = json!(dc);
        visitor.post("/v4/thanks", &view).await;
    }
    visitor.post("/v4/notif-on", &json!({})).await;
    visitor.post("/v4/error", &json!({"oops": 1})).await;

    let now = periods_api::db::now();
    let from = now - 60_000;
    let to = now + 60_000;

    let buckets = admin
        .get(&format!(
            "/v4/admin/bucket/hits?from={from}&to={to}&buckets=2"
        ))
        .await
        .json();
    assert_eq!(buckets["data"]["table"], "hits");
    let counts: Vec<u64> = buckets["data"]["buckets"]
        .as_object()
        .unwrap()
        .values()
        .map(|v| v.as_u64().unwrap())
        .collect();
    assert_eq!(counts.iter().sum::<u64>(), 3);
    assert_eq!(
        buckets["data"]["buckets"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap(),
        &from.to_string()
    );

    let report = admin
        .get(&format!("/v4/admin/analytics?from={from}&to={to}"))
        .await
        .json();
    let data = &report["data"];
    let keys: Vec<&str> = data
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "hits",
            "devices",
            "errors",
            "events",
            "users",
            "totals",
            "analysis_time"
        ]
    );

    assert_eq!(data["hits"]["count"], 3);
    assert_eq!(data["hits"]["hits_from_users"], 3);
    assert_eq!(
        data["hits"]["version"],
        json!([{"value": "4.2.2", "count": 3}])
    );
    assert_eq!(
        data["hits"]["user_theme"],
        json!([{"value": 3, "count": 3}])
    );
    // Means are decimals with 4 places, and whole numbers have no fraction,
    // as JavaScript writes them.
    let dc = &data["hits"]["dc"];
    assert_eq!((&dc["max"], &dc["min"]), (&json!(1372), &json!(1371)));
    assert_eq!(dc["avg"].to_string(), "1371.3333");
    assert!((dc["std"].as_f64().unwrap() - 0.4714).abs() < 1e-4);
    assert_eq!(
        data["hits"]["pc"].to_string(),
        r#"{"max":1774,"min":1774,"avg":1774,"std":0}"#
    );
    assert_eq!(data["hits"]["unique_devices"], 1);
    assert_eq!(data["hits"]["unique_users"][0]["email"], "ada@example.com");
    assert_eq!(
        data["hits"]["unique_users"][0]["period_names"],
        r#"{"Period 1": "Math"}"#
    );
    assert_eq!(data["hits"]["top_devices"][0]["count"], 3);
    assert_eq!(
        data["hits"]["top_devices"][0]["registered_to"],
        "ada@example.com"
    );
    assert_eq!(data["devices"]["count"], 2);
    assert_eq!(data["devices"]["count_registered"], 2);
    assert_eq!(
        data["devices"]["platform"],
        json!([{"value": "MacIntel", "count": 2}])
    );
    assert_eq!(data["errors"][0]["error"], r#"{"oops":1}"#);
    assert_eq!(
        data["events"],
        json!({"count": 2, "upt_pref": 1, "notif_on": 1})
    );
    assert_eq!(data["users"]["list"].as_array().unwrap().len(), 2);
    assert_eq!(data["totals"]["hits"], 3);
    assert_eq!(data["totals"]["devices"]["registered"], 2);
    assert_eq!(data["totals"]["users"]["count"], 2);
    assert_eq!(data["totals"]["errors"], 1);
    assert_eq!(data["totals"]["events"], 2);
}

// Schema

#[sqlx::test]
async fn schema_check_matches_schema_sql(pool: MySqlPool) {
    let db = connect(&pool).await;
    db.create_schema().await.unwrap();
    assert_eq!(db.schema_problems().await.unwrap(), Vec::<String>::new());
    // Creating the schema again leaves the tables alone.
    db.create_schema().await.unwrap();

    sqlx::query("ALTER TABLE users MODIFY theme INT, DROP COLUMN rooms, ADD COLUMN settings JSON")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        db.schema_problems().await.unwrap(),
        [
            "users.theme is int, not tinyint unsigned",
            "users.rooms is missing"
        ]
    );
}

/// The tables production had before `migrate-utf8mb4.sql`.
const LATIN1_TABLES: &str = include_str!("support/latin1_tables.sql");
const UTF8MB4_MIGRATION: &str = include_str!("../migrate-utf8mb4.sql");
const TABLES: [&str; 5] = ["devices", "users", "hits", "events", "errors"];

/// Each table's `SHOW CREATE TABLE`, without its next `AUTO_INCREMENT` value.
async fn table_definitions(pool: &MySqlPool) -> Vec<String> {
    let mut definitions = Vec::new();
    for table in TABLES {
        let (_, definition): (String, String) =
            sqlx::query_as(sqlx::AssertSqlSafe(format!("SHOW CREATE TABLE {table}")))
                .fetch_one(pool)
                .await
                .unwrap();
        definitions.push(match definition.split_once(" AUTO_INCREMENT=") {
            Some((before, after)) => {
                before.to_owned() + after.trim_start_matches(|c: char| c.is_ascii_digit())
            }
            None => definition,
        });
    }
    definitions
}

/// Every row of every table as JSON text, which reads latin1 and utf8mb4
/// alike.
async fn all_rows(pool: &MySqlPool) -> Vec<String> {
    let mut rows = Vec::new();
    for table in TABLES {
        let columns: Vec<String> = sqlx::query_scalar(
            "SELECT CAST(COLUMN_NAME AS CHAR) FROM information_schema.COLUMNS \
             WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? ORDER BY ORDINAL_POSITION",
        )
        .bind(table)
        .fetch_all(pool)
        .await
        .unwrap();
        let columns = columns
            .iter()
            .map(|column| format!("`{column}`"))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!("SELECT CAST(JSON_ARRAY({columns}) AS CHAR) FROM {table} ORDER BY 1");
        let table_rows: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_all(pool)
            .await
            .unwrap();
        rows.extend(table_rows.into_iter().map(|row| format!("{table} {row}")));
    }
    rows
}

/// `migrate-utf8mb4.sql` turns production's latin1 tables into the ones
/// `schema.sql` makes, keeping every value.
#[sqlx::test]
async fn utf8mb4_migration_makes_production_tables_like_schema_sql(pool: MySqlPool) {
    // The tables schema.sql makes, even where the database's default is latin1.
    let database: String = sqlx::query_scalar("SELECT DATABASE()")
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "ALTER DATABASE `{database}` CHARACTER SET latin1"
    )))
    .execute(&pool)
    .await
    .unwrap();
    connect(&pool).await.create_schema().await.unwrap();
    let schema_sql_tables = table_definitions(&pool).await;
    assert!(
        schema_sql_tables
            .iter()
            .all(|table| table.contains("CHARSET=utf8mb4")),
        "{schema_sql_tables:?}"
    );
    sqlx::query("DROP TABLE devices, users, hits, events, errors")
        .execute(&pool)
        .await
        .unwrap();

    // Production's tables, which take Western European text...
    sqlx::raw_sql(LATIN1_TABLES).execute(&pool).await.unwrap();
    let (app, pool) = setup(pool).await;
    let mut browser = Browser::new(&app);
    let mut init = init_body();
    init["user_agent"] = json!("Mozilla/5.0 (Zoë’s “Chromebook” – €5)");
    assert_eq!(
        browser.post("/v4/init", &init).await.json()["success"],
        true
    );
    let login = json!({"google_token": "accented:zoe@example.com"});
    assert_eq!(browser.post("/v4/login", &login).await.body, OK);
    let mut view = page_view();
    view["user_period"] = json!("Período 1 – Álgebra");
    assert_eq!(browser.post("/v4/thanks", &view).await.body, OK);
    let report = json!({"message": "café €5 – naïve"});
    assert_eq!(browser.post("/v4/error", &report).await.body, OK);
    // ...but not other alphabets or emoji.
    view["user_period"] = json!("数学 📐");
    assert_eq!(
        browser.post("/v4/thanks", &view).await.body,
        error("server_error")
    );
    let rows = all_rows(&pool).await;
    assert!(rows.iter().any(|row| row.contains("O’Brien")), "{rows:?}");

    sqlx::raw_sql(UTF8MB4_MIGRATION)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(table_definitions(&pool).await, schema_sql_tables);
    assert_eq!(all_rows(&pool).await, rows);
    let default: String = sqlx::query_scalar(
        "SELECT CAST(DEFAULT_CHARACTER_SET_NAME AS CHAR) FROM information_schema.SCHEMATA \
         WHERE SCHEMA_NAME = DATABASE()",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(default, "utf8mb4");
    let db = connect(&pool).await;
    assert_eq!(db.schema_problems().await.unwrap(), Vec::<String>::new());

    // Restarted, as the migration says (its connections from before would
    // still convert to latin1 in statements they prepared), the API keeps
    // any text.
    browser.router = setup(pool).await.0;
    assert_eq!(browser.post("/v4/thanks", &view).await.body, OK);
    let login = json!({"google_token": "worldwide:wei@example.com"});
    assert_eq!(browser.post("/v4/login", &login).await.body, OK);
    let account = browser.get("/v4/account").await.json();
    assert_eq!(account["data"]["first_name"], WORLDWIDE_NAME.0);
    assert_eq!(account["data"]["last_name"], WORLDWIDE_NAME.1);
}
