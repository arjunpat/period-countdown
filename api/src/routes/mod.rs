//! Request handlers, grouped by area.

mod account;
mod admin;
mod analytics;
pub mod public;

use axum::{
    Router, middleware,
    routing::{get, post},
};

use crate::{AppState, response, session};

/// The `/v4` endpoints. Every request, even to an unknown path, first goes
/// through [`session::identify`].
pub fn v4_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/init", post(account::init))
        .route("/account", get(account::account))
        .route("/login", post(account::login))
        .route("/logout", post(account::logout))
        .route("/update-preferences", post(account::update_preferences))
        .route("/thanks", post(analytics::thanks))
        .route("/thanks-again", post(analytics::thanks_again))
        .route("/error", post(analytics::error))
        .route("/notif-on", post(analytics::notif_on))
        .nest("/admin", admin::router(state.clone()))
        .fallback(response::not_found)
        .method_not_allowed_fallback(response::not_found)
        .layer(middleware::from_fn_with_state(state, session::identify))
}
