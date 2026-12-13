//! Endpoints that need no session: the clock, school data, and themes.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::{
    Router,
    extract::{Path, State},
    response::Response,
    routing::get,
};

use crate::{
    AppState,
    response::{self, cached_json_body},
    schools::SchoolDocuments,
    themes::THEMES,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/time", get(time))
        .route("/schools", get(schools))
        .route("/school/{id}", get(school))
        .route("/schedule/{id}", get(schedule))
        .route("/periods/{id}", get(periods))
        .route("/themes", get(themes))
}

/// The server's clock in milliseconds since the Unix epoch, which clients use
/// to correct for their own clock being off.
async fn time() -> Response {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is after 1970");
    response::success(u64::try_from(now.as_millis()).expect("time fits in u64"))
}

async fn schools(State(state): State<AppState>) -> Response {
    cached_json_body(state.schools.list.clone(), "max-age=43200")
}

async fn school(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    school_document(&state, &id, |docs| &docs.school, "public, max-age=43200")
}

async fn schedule(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    // Schedules change more often than school definitions, so cache them briefly.
    school_document(&state, &id, |docs| &docs.schedule, "public, max-age=900")
}

async fn periods(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    school_document(&state, &id, |docs| &docs.periods, "max-age=43200")
}

fn school_document(
    state: &AppState,
    id: &str,
    pick: impl Fn(&SchoolDocuments) -> &String,
    cache_control: &'static str,
) -> Response {
    match state.schools.get(id) {
        Some(documents) => cached_json_body(pick(documents).clone(), cache_control),
        None => response::error("missing_school"),
    }
}

async fn themes() -> Response {
    let body = serde_json::to_string(&THEMES).expect("themes serialize to JSON");
    cached_json_body(body, "max-age=43200")
}
