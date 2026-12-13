//! The periods.io API server.
//!
//! - Public, cacheable endpoints: the clock, school schedules, and themes
//!   ([`routes::public`]).
//! - `/v4`: endpoints for a browser's device and its signed-in user
//!   ([`session`] explains devices and the cookie that identifies them).
//! - `/v4/admin`: usage reports for admins.
//!
//! Every response uses the envelope described in [`response`].

mod body;
pub mod config;
mod cors;
pub mod db;
mod error;
mod google;
mod js;
mod response;
mod routes;
mod schools;
mod session;
mod themes;

use std::sync::Arc;

use axum::{Router, extract::DefaultBodyLimit, middleware};
use timing_data::Dataset;
use tower_http::trace::TraceLayer;

pub use cors::AllowedOrigins;

use crate::{db::Db, google::Google, schools::SchoolCatalog, session::Sessions};

/// What every request handler can use. It's built once at startup and never
/// changes; changing the school data or settings takes a restart.
#[derive(Clone)]
pub struct AppState(Arc<Shared>);

pub struct Shared {
    schools: SchoolCatalog,
    db: Db,
    sessions: Sessions,
    google: Google,
    admin_emails: Vec<String>,
}

impl std::ops::Deref for AppState {
    type Target = Shared;

    fn deref(&self) -> &Shared {
        &self.0
    }
}

/// Settings for the endpoints that use the database.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Signs the `periods_io` cookie. Changing it signs everyone out.
    pub jwt_secret: String,
    /// Production cookies are shared across periods.io subdomains.
    pub production: bool,
    /// Signed-in users who can see the admin reports.
    pub admin_emails: Vec<String>,
    /// Where Google sign-in tokens are checked.
    pub google_userinfo_url: String,
}

impl AppState {
    pub fn new(dataset: &Dataset, db: Db, settings: Settings) -> Self {
        Self(Arc::new(Shared {
            schools: SchoolCatalog::new(dataset),
            db,
            sessions: Sessions::new(&settings.jwt_secret, settings.production),
            google: Google::new(settings.google_userinfo_url),
            admin_emails: settings.admin_emails,
        }))
    }
}

impl Shared {
    fn is_admin(&self, email: &str) -> bool {
        self.admin_emails.iter().any(|admin| admin == email)
    }
}

/// Builds the application's router.
pub fn app(state: AppState, origins: AllowedOrigins) -> Router {
    Router::new()
        .merge(routes::public::router())
        .nest("/v4", routes::v4_router(state.clone()))
        // Unknown paths, and known paths with the wrong method, get the
        // envelope rather than a bare 404 or 405.
        .fallback(response::not_found)
        .method_not_allowed_fallback(response::not_found)
        .with_state(state)
        .layer(middleware::from_fn_with_state(
            Arc::new(origins),
            cors::headers,
        ))
        .layer(DefaultBodyLimit::max(body::MAX_BYTES))
        .layer(TraceLayer::new_for_http())
}
