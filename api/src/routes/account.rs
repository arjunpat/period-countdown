//! Signing in and out, and account settings.

use axum::{extract::State, response::Response};
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::{
    AppState,
    body::JsonBody,
    db::Preferences,
    error::AppResult,
    js, response,
    session::Device,
    themes::{THEMES, Theme},
};

/// The school shown to users whose saved school no longer exists.
const DEFAULT_SCHOOL: &str = "mvhs";

/// `POST /v4/init`: creates a device, if the request has no valid cookie.
/// (That is done by the device middleware; this just answers.)
pub async fn init() -> Response {
    response::ok()
}

/// `GET /v4/account`: the signed-in user's account and settings, or
/// `{"success":false,"error":404}` when the device isn't signed in.
pub async fn account(State(state): State<AppState>, device: Device) -> AppResult {
    let Some(user) = state.db.user_by_device(&device.id).await? else {
        return Ok(response::error(404));
    };

    let theme = user
        .theme
        .filter(|&theme| usize::from(theme) < THEMES.len())
        .unwrap_or(0);
    let school = user
        .school
        .as_deref()
        .filter(|&school| state.schools.contains(school))
        .unwrap_or(DEFAULT_SCHOOL);

    Ok(response::success(Account {
        email: &user.email,
        profile_pic: user.profile_pic.as_deref(),
        first_name: user.first_name.as_deref(),
        last_name: user.last_name.as_deref(),
        theme: ThemeChoice {
            theme,
            colors: &THEMES[usize::from(theme)],
        },
        admin: state.is_admin(&user.email).then_some(true),
        school,
        period_names: stored_object(user.period_names.as_deref()),
        rooms: stored_object(user.rooms.as_deref()),
    }))
}

#[derive(Serialize)]
struct Account<'a> {
    email: &'a str,
    profile_pic: Option<&'a str>,
    first_name: Option<&'a str>,
    last_name: Option<&'a str>,
    theme: ThemeChoice<'a>,
    /// Present (and `true`) only for admins.
    #[serde(skip_serializing_if = "Option::is_none")]
    admin: Option<bool>,
    school: &'a str,
    period_names: Value,
    rooms: Value,
}

/// `{"theme": 3, "n": ..., "b": ..., "c": ..., "t": ...}`
#[derive(Serialize)]
struct ThemeChoice<'a> {
    theme: u8,
    #[serde(flatten)]
    colors: &'a Theme,
}

/// A JSON column holding an object; `{}` if it's empty or holds anything else
/// falsy.
fn stored_object(text: Option<&str>) -> Value {
    let value = text.and_then(|text| match serde_json::from_str(text) {
        Ok(value) => Some(value),
        Err(error) => {
            tracing::warn!(%error, "unreadable JSON in users table");
            None
        }
    });
    value
        .filter(js::truthy)
        .unwrap_or_else(|| Value::Object(Map::new()))
}

/// `POST /v4/login`, `{"google_token": "..."}`: signs the device in to the
/// Google account the OAuth access token belongs to, creating the user on
/// first sign-in. `bad_token` if Google doesn't accept the token.
pub async fn login(State(state): State<AppState>, device: Device, body: JsonBody) -> AppResult {
    let Some(token) = body.get("google_token").as_str() else {
        return Ok(response::error("bad_token"));
    };
    let Some(profile) = state.google.profile(token).await? else {
        return Ok(response::error("bad_token"));
    };
    state.db.save_user(&profile).await?;
    state.db.sign_in(&device.id, &profile.email).await?;
    Ok(response::ok())
}

/// `POST /v4/logout`.
pub async fn logout(State(state): State<AppState>, device: Device) -> AppResult {
    state.db.sign_out(&device.id).await?;
    Ok(response::ok())
}

/// `POST /v4/update-preferences`:
///
/// ```json
/// {
///   "theme": 3,
///   "school": "mvhs",
///   "period_names": {"Period 1": "Math"},
///   "rooms": {"Period 1": {"type": "url", "url": "https://..."}}
/// }
/// ```
///
/// `bad_data` if the settings are invalid; `not_logged_in` if the device
/// isn't signed in.
pub async fn update_preferences(
    State(state): State<AppState>,
    device: Device,
    body: JsonBody,
) -> AppResult {
    let Some(preferences) = preferences(&state, &body) else {
        return Ok(response::error("bad_data"));
    };
    let Some(email) = state.db.registered_email(&device.id).await? else {
        return Ok(response::error("not_logged_in"));
    };
    state.db.save_preferences(&email, &preferences).await?;
    state
        .db
        .record_preferences_update(&email, &device.id)
        .await?;
    Ok(response::ok())
}

/// At most this many renamed periods.
const MAX_PERIOD_NAMES: usize = 20;
/// Period names, and the periods they rename, are at most this long (in
/// UTF-16 code units, as the account page counts them).
const MAX_NAME_LENGTH: usize = 40;

/// Validates settings. Rooms that aren't meeting links are dropped rather
/// than rejected.
fn preferences(state: &AppState, body: &JsonBody) -> Option<Preferences> {
    let theme = body
        .get("theme")
        .as_u64()
        .filter(|&theme| theme < THEMES.len() as u64)?;
    let school = body
        .get("school")
        .as_str()
        .filter(|&school| state.schools.contains(school))?;

    let period_names = body.get("period_names").as_object()?;
    let valid_name = |(period, name): (&String, &Value)| {
        js::length(period) <= MAX_NAME_LENGTH
            && name
                .as_str()
                .is_some_and(|name| js::length(name) <= MAX_NAME_LENGTH)
    };
    if period_names.len() > MAX_PERIOD_NAMES || !period_names.iter().all(valid_name) {
        return None;
    }

    let rooms: Map<String, Value> = body
        .get("rooms")
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(period, _)| js::length(period) < MAX_NAME_LENGTH)
        .filter_map(|(period, room)| {
            let url = room.get("url")?.as_str()?;
            (room.get("type")? == "url")
                .then(|| (period.clone(), json!({"type": "url", "url": url})))
        })
        .collect();

    Some(Preferences {
        school: school.to_owned(),
        theme: u8::try_from(theme).expect("theme is below THEMES.len()"),
        period_names: Value::Object(period_names.clone()).to_string(),
        rooms: Value::Object(rooms).to_string(),
    })
}
