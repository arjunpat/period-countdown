//! Settings read from the environment (and a `.env` file, if present).
//!
//! See `api/README.md` for the full list.

use std::{env, path::PathBuf};

#[derive(Debug, Clone)]
pub struct Config {
    /// `HOST`: the address to listen on. The default, `localhost`, listens on
    /// every loopback address it resolves to (usually `127.0.0.1` and `::1`),
    /// so a proxy can reach the server either way but nothing else can.
    pub host: String,
    /// `PORT`, required.
    pub port: u16,
    /// `NODE_ENV=production`. Controls cookie attributes and allowed origins.
    pub production: bool,
    /// `TIMING_DATA_DIR`, default `timing-data/data` (relative to the working directory).
    pub timing_data_dir: PathBuf,
    pub database: DatabaseConfig,
    /// `JWT_SECRET`, required: signs the `periods_io` cookie. Changing it signs
    /// every visitor out.
    pub jwt_secret: String,
    /// `ADMIN_EMAILS`: comma-separated accounts that can see analytics.
    pub admin_emails: Vec<String>,
    /// `GOOGLE_USERINFO_URL`, for tests: where sign-in tokens are checked.
    pub google_userinfo_url: String,
}

/// `MYSQL_HOST`, `MYSQL_PORT` (default 3306), `MYSQL_USER`, `MYSQL_PASS`, `MYSQL_DB`.
#[derive(Clone)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub name: String,
}

impl std::fmt::Debug for DatabaseConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DatabaseConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("user", &self.user)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

pub const GOOGLE_USERINFO_URL: &str = "https://www.googleapis.com/oauth2/v3/userinfo";

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("missing environment variable {0}")]
    Missing(&'static str),
    #[error("invalid value for {name}: {value:?}")]
    Invalid { name: &'static str, value: String },
}

impl Config {
    /// Reads settings from the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            host: optional("HOST").unwrap_or_else(|| "localhost".to_owned()),
            port: parse("PORT", &required("PORT")?)?,
            production: optional("NODE_ENV").as_deref() == Some("production"),
            timing_data_dir: timing_data_dir(),
            database: DatabaseConfig {
                host: required("MYSQL_HOST")?,
                port: parse_or("MYSQL_PORT", 3306)?,
                user: required("MYSQL_USER")?,
                password: optional("MYSQL_PASS").unwrap_or_default(),
                name: required("MYSQL_DB")?,
            },
            jwt_secret: required("JWT_SECRET")?,
            admin_emails: optional("ADMIN_EMAILS").map_or_else(Vec::new, |emails| {
                emails
                    .split(',')
                    .map(str::trim)
                    .filter(|email| !email.is_empty())
                    .map(str::to_owned)
                    .collect()
            }),
            google_userinfo_url: optional("GOOGLE_USERINFO_URL")
                .unwrap_or_else(|| GOOGLE_USERINFO_URL.to_owned()),
        })
    }
}

/// `TIMING_DATA_DIR`, default `timing-data/data`. Read on its own by
/// `check-data`, which needs nothing else.
pub fn timing_data_dir() -> PathBuf {
    optional("TIMING_DATA_DIR").map_or_else(|| PathBuf::from("timing-data/data"), PathBuf::from)
}

fn optional(name: &'static str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

fn required(name: &'static str) -> Result<String, ConfigError> {
    optional(name).ok_or(ConfigError::Missing(name))
}

fn parse<T: std::str::FromStr>(name: &'static str, value: &str) -> Result<T, ConfigError> {
    value.parse().map_err(|_| ConfigError::Invalid {
        name,
        value: value.to_owned(),
    })
}

fn parse_or<T: std::str::FromStr>(name: &'static str, default: T) -> Result<T, ConfigError> {
    optional(name).map_or(Ok(default), |value| parse(name, &value))
}
