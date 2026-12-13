//! The MySQL database: connection, schema, and the queries behind `/v4`.
//! (The admin reports keep their queries with their handlers.)
//!
//! Values must fit their columns, or MySQL refuses the whole row, so text is
//! cut to fit and numbers out of range are stored as `NULL`.

use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use rand::{RngExt, distr::Alphanumeric};
use sqlx::{
    MySql,
    mysql::{MySqlArguments, MySqlConnectOptions, MySqlPool, MySqlPoolOptions},
    query::Query,
};

use crate::config::DatabaseConfig;

const SCHEMA: &str = include_str!("../schema.sql");

#[derive(Debug, Clone)]
pub struct Db {
    pool: MySqlPool,
    row_times: Arc<RowClock>,
}

impl Db {
    /// Connects, failing if the database can't be reached.
    pub async fn connect(config: &DatabaseConfig) -> sqlx::Result<Self> {
        Self::connect_with(connect_options(config)).await
    }

    /// Connects with options built elsewhere, such as a test database's.
    pub async fn connect_with(options: MySqlConnectOptions) -> sqlx::Result<Self> {
        pool_options().connect_with(options).await.map(Self::new)
    }

    /// A pool that connects on first use, for code that may never query.
    pub fn connect_lazy(config: &DatabaseConfig) -> Self {
        Self::new(pool_options().connect_lazy_with(connect_options(config)))
    }

    /// Pools are always made with `pool_options`, so tests use the server's
    /// settings.
    fn new(pool: MySqlPool) -> Self {
        Self {
            pool,
            row_times: Arc::default(),
        }
    }

    pub fn pool(&self) -> &MySqlPool {
        &self.pool
    }

    /// Creates any missing tables. Existing tables are left as they are.
    pub async fn create_schema(&self) -> sqlx::Result<()> {
        sqlx::raw_sql(SCHEMA).execute(&self.pool).await.map(drop)
    }

    /// The MySQL server's version, such as `8.0.36`.
    pub async fn server_version(&self) -> sqlx::Result<String> {
        sqlx::query_scalar("SELECT VERSION()")
            .fetch_one(&self.pool)
            .await
    }

    /// Differences between the tables in the database and `schema.sql` that
    /// would break queries: missing columns, or columns of another type.
    /// Extra columns are fine.
    pub async fn schema_problems(&self) -> sqlx::Result<Vec<String>> {
        let columns: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT CAST(TABLE_NAME AS CHAR), CAST(COLUMN_NAME AS CHAR), CAST(COLUMN_TYPE AS CHAR) \
             FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE()",
        )
        .fetch_all(&self.pool)
        .await?;
        let problems = EXPECTED_COLUMNS
            .iter()
            .filter_map(|&(table, column, expected)| {
                let found = columns
                    .iter()
                    .find(|(t, c, _)| t == table && c == column)
                    .map(|(_, _, found)| normalize_column_type(found));
                match found {
                    None => Some(format!("{table}.{column} is missing")),
                    Some(found) if found != expected => {
                        Some(format!("{table}.{column} is {found}, not {expected}"))
                    }
                    Some(_) => None,
                }
            })
            .collect();
        Ok(problems)
    }

    // Devices

    /// Creates a device and returns its id: 10 random letters and digits.
    pub async fn create_device(&self, device: &NewDevice<'_>) -> sqlx::Result<String> {
        let mut attempts = 0;
        loop {
            let id = new_device_id();
            let result = sqlx::query(
                "INSERT INTO devices (device_id, time, platform, user_agent, browser) \
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(now())
            .bind(fit(device.platform, 30))
            // TINYTEXT holds 255 bytes, not characters.
            .bind(fit_bytes(device.user_agent, 255))
            .bind(fit(&device.browser, 30))
            .execute(&self.pool)
            .await;
            attempts += 1;
            match result {
                Err(error) if attempts < 3 && is_duplicate(&error) => {}
                result => return result.map(|_| id),
            }
        }
    }

    /// The email of the user a device is signed in to, if any.
    pub async fn registered_email(&self, device_id: &str) -> sqlx::Result<Option<String>> {
        let email: Option<Option<String>> =
            sqlx::query_scalar("SELECT registered_to FROM devices WHERE device_id = ?")
                .bind(device_id)
                .fetch_optional(&self.pool)
                .await?;
        Ok(email.flatten())
    }

    pub async fn sign_in(&self, device_id: &str, email: &str) -> sqlx::Result<()> {
        sqlx::query("UPDATE devices SET registered_to = ?, time_registered = ? WHERE device_id = ?")
            .bind(email)
            .bind(now())
            .bind(device_id)
            .execute(&self.pool)
            .await
            .map(drop)
    }

    pub async fn sign_out(&self, device_id: &str) -> sqlx::Result<()> {
        sqlx::query(
            "UPDATE devices SET registered_to = NULL, time_registered = NULL WHERE device_id = ?",
        )
        .bind(device_id)
        .execute(&self.pool)
        .await
        .map(drop)
    }

    // Users

    /// The user a device is signed in to.
    pub async fn user_by_device(&self, device_id: &str) -> sqlx::Result<Option<User>> {
        sqlx::query_as(
            "SELECT email, profile_pic, first_name, last_name, theme, \
                CAST(period_names AS CHAR) AS period_names, school, \
                CAST(rooms AS CHAR) AS rooms \
             FROM users \
             WHERE email IN (SELECT registered_to FROM devices WHERE device_id = ?) \
             LIMIT 1",
        )
        .bind(device_id)
        .fetch_optional(&self.pool)
        .await
    }

    /// Adds a user on first sign-in; afterwards, refreshes their name and
    /// picture from Google.
    pub async fn save_user(&self, profile: &Profile) -> sqlx::Result<()> {
        let first_name = profile.first_name.as_deref().map(|name| fit(name, 50));
        let last_name = profile.last_name.as_deref().map(|name| fit(name, 50));
        let picture = profile.picture.as_deref().map(|url| fit(url, 1000));
        sqlx::query(
            "INSERT INTO users (email, first_name, last_name, profile_pic, time) \
             VALUES (?, ?, ?, ?, ?) \
             ON DUPLICATE KEY UPDATE first_name = ?, last_name = ?, profile_pic = ?",
        )
        .bind(&profile.email)
        .bind(first_name)
        .bind(last_name)
        .bind(picture)
        .bind(now())
        .bind(first_name)
        .bind(last_name)
        .bind(picture)
        .execute(&self.pool)
        .await
        .map(drop)
    }

    pub async fn save_preferences(
        &self,
        email: &str,
        preferences: &Preferences,
    ) -> sqlx::Result<()> {
        sqlx::query(
            "UPDATE users SET school = ?, theme = ?, period_names = ?, rooms = ? WHERE email = ?",
        )
        .bind(&preferences.school)
        .bind(preferences.theme)
        .bind(&preferences.period_names)
        .bind(&preferences.rooms)
        .bind(email)
        .execute(&self.pool)
        .await
        .map(drop)
    }

    // Events

    /// Records that a user saved their preferences. Saves within five minutes
    /// of each other count once: the latest replaces the earlier ones.
    pub async fn record_preferences_update(
        &self,
        email: &str,
        device_id: &str,
    ) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM events WHERE time > ? AND email = ? AND event = 'upt_pref'")
            .bind(now().saturating_sub(5 * 60 * 1000))
            .bind(email)
            .execute(&self.pool)
            .await?;
        self.insert_at_unique_time(
            "INSERT INTO events (time, email, event, item_id) VALUES (?, ?, 'upt_pref', ?)",
            |query| query.bind(email).bind(device_id),
        )
        .await
    }

    /// Records that a device turned on notifications. Returns `false` if it
    /// already had.
    pub async fn enable_notifications(&self, device_id: &str) -> sqlx::Result<bool> {
        let existing: Option<String> = sqlx::query_scalar(
            "SELECT event FROM events WHERE event = 'notif_on' AND item_id = ? LIMIT 1",
        )
        .bind(device_id)
        .fetch_optional(&self.pool)
        .await?;
        if existing.is_some() {
            return Ok(false);
        }
        self.insert_at_unique_time(
            "INSERT INTO events (time, event, item_id) VALUES (?, 'notif_on', ?)",
            |query| query.bind(device_id),
        )
        .await?;
        Ok(true)
    }

    // Hits and errors

    /// Records a page view.
    pub async fn insert_hit(&self, hit: &Hit<'_>) -> sqlx::Result<()> {
        self.insert_at_unique_time(
            "INSERT INTO hits (time, device_id, ip, pathname, referrer, version, school, period, \
                dc, pc, rt, dns, tti, ttfb, user_theme, user_period) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            |query| {
                query
                    .bind(hit.device_id)
                    .bind(hit.ip.map(|ip| fit(ip, 50)))
                    .bind(fit(hit.pathname, 100))
                    .bind(fit(hit.referrer, 100))
                    .bind(fit(hit.version, 20))
                    .bind(fit(hit.school, 20))
                    .bind(fit(hit.period, 100))
                    .bind(hit.timings.dc)
                    .bind(hit.timings.pc)
                    .bind(hit.timings.rt)
                    .bind(hit.timings.dns)
                    .bind(hit.timings.tti)
                    .bind(hit.timings.ttfb)
                    .bind(hit.user_theme)
                    .bind(hit.user_period.map(|period| fit(period, 40)))
            },
        )
        .await
    }

    /// Records when a device left the page it last viewed.
    pub async fn record_leave(&self, device_id: &str) -> sqlx::Result<()> {
        sqlx::query("UPDATE hits SET leave_time = ? WHERE device_id = ? ORDER BY time DESC LIMIT 1")
            .bind(now())
            .bind(device_id)
            .execute(&self.pool)
            .await
            .map(drop)
    }

    /// Records an error a frontend reported.
    pub async fn insert_error(&self, device_id: &str, error: &str) -> sqlx::Result<()> {
        sqlx::query("INSERT INTO errors (time, device_id, error) VALUES (?, ?, ?)")
            .bind(now())
            .bind(device_id)
            .bind(error)
            .execute(&self.pool)
            .await
            .map(drop)
    }

    /// Runs an insert whose first parameter is the row's time, the primary
    /// key of `hits` and `events` (see the TODO in `schema.sql`). Times come
    /// from [`RowClock`], so this server's rows never collide; a collision with
    /// a row written before a restart moves on to a later millisecond rather
    /// than lose the row.
    async fn insert_at_unique_time(
        &self,
        sql: &'static str,
        bind_rest: impl Fn(
            Query<'static, MySql, MySqlArguments>,
        ) -> Query<'static, MySql, MySqlArguments>,
    ) -> sqlx::Result<()> {
        let mut time = self.row_times.next(now());
        loop {
            let result = bind_rest(sqlx::query(sql).bind(time))
                .execute(&self.pool)
                .await;
            match result {
                Err(error) if is_duplicate(&error) && time < now() + 1000 => {
                    time = self.row_times.next(time + 1);
                }
                result => return result.map(drop),
            }
        }
    }
}

/// Hands out row times: the current time in milliseconds, except that no time
/// is given out twice. Rows written in the same millisecond get the following
/// ones, so a burst of page views is spread over a few milliseconds instead
/// of competing for one.
#[derive(Debug, Default)]
struct RowClock {
    last: AtomicU64,
}

impl RowClock {
    /// The earliest time from `at_least` on that hasn't been given out.
    fn next(&self, at_least: u64) -> u64 {
        let take = |last: u64| at_least.max(last + 1);
        take(self.last.update(Ordering::Relaxed, Ordering::Relaxed, take))
    }
}

/// The columns of `schema.sql`, with their types as MySQL reports them.
const EXPECTED_COLUMNS: &[(&str, &str, &str)] = &[
    ("devices", "device_id", "varchar(30)"),
    ("devices", "time", "bigint unsigned"),
    ("devices", "platform", "varchar(30)"),
    ("devices", "browser", "varchar(30)"),
    ("devices", "user_agent", "tinytext"),
    ("devices", "registered_to", "varchar(100)"),
    ("devices", "time_registered", "bigint unsigned"),
    ("users", "email", "varchar(100)"),
    ("users", "time", "bigint unsigned"),
    ("users", "first_name", "varchar(50)"),
    ("users", "last_name", "varchar(50)"),
    ("users", "profile_pic", "varchar(1000)"),
    ("users", "school", "varchar(20)"),
    ("users", "theme", "tinyint unsigned"),
    ("users", "period_names", "json"),
    ("users", "rooms", "json"),
    ("hits", "time", "bigint unsigned"),
    ("hits", "device_id", "varchar(30)"),
    ("hits", "leave_time", "bigint unsigned"),
    ("hits", "ip", "varchar(50)"),
    ("hits", "pathname", "varchar(100)"),
    ("hits", "referrer", "varchar(100)"),
    ("hits", "version", "varchar(20)"),
    ("hits", "school", "varchar(20)"),
    ("hits", "period", "varchar(100)"),
    ("hits", "dc", "smallint unsigned"),
    ("hits", "pc", "smallint unsigned"),
    ("hits", "rt", "smallint unsigned"),
    ("hits", "dns", "smallint unsigned"),
    ("hits", "tti", "smallint unsigned"),
    ("hits", "ttfb", "smallint unsigned"),
    ("hits", "user_theme", "tinyint unsigned"),
    ("hits", "user_period", "varchar(40)"),
    ("events", "time", "bigint unsigned"),
    ("events", "email", "varchar(100)"),
    ("events", "event", "varchar(30)"),
    ("events", "item_id", "varchar(30)"),
    ("errors", "db_id", "smallint unsigned"),
    ("errors", "time", "bigint unsigned"),
    ("errors", "device_id", "varchar(30)"),
    ("errors", "error", "text"),
];

/// `bigint(20) unsigned` (MySQL before 8.0.19) becomes `bigint unsigned`.
fn normalize_column_type(column_type: &str) -> String {
    let column_type = column_type.to_ascii_lowercase();
    match column_type.split_once('(') {
        Some((base, rest)) if base.ends_with("int") => {
            let after = rest.split_once(')').map_or("", |(_, after)| after);
            format!("{base}{after}")
        }
        _ => column_type,
    }
}

/// A browser's description of itself, from `/v4/init`.
#[derive(Debug)]
pub struct NewDevice<'a> {
    pub user_agent: &'a str,
    pub platform: &'a str,
    /// Detected browser names joined with commas, such as `chrome,edge_chromium`.
    pub browser: String,
}

#[derive(Debug, sqlx::FromRow)]
pub struct User {
    pub email: String,
    pub profile_pic: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub theme: Option<u8>,
    /// JSON text: `{"Period 1": "Math", ...}`.
    pub period_names: Option<String>,
    pub school: Option<String>,
    /// JSON text: `{"Period 1": {"type": "url", "url": "..."}, ...}`.
    pub rooms: Option<String>,
}

/// A Google account, as Google describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub picture: Option<String>,
}

/// A user's settings from account.periods.io.
#[derive(Debug)]
pub struct Preferences {
    pub school: String,
    pub theme: u8,
    /// JSON text.
    pub period_names: String,
    /// JSON text.
    pub rooms: String,
}

/// A page view, from `/v4/thanks`.
#[derive(Debug)]
pub struct Hit<'a> {
    pub device_id: &'a str,
    pub ip: Option<&'a str>,
    pub pathname: &'a str,
    pub referrer: &'a str,
    pub version: &'a str,
    pub school: &'a str,
    pub period: &'a str,
    pub timings: Timings,
    pub user_theme: Option<u8>,
    pub user_period: Option<&'a str>,
}

/// Page load timings in milliseconds; `None` if missing or out of range.
#[derive(Debug, Default, Clone, Copy)]
pub struct Timings {
    pub dns: Option<u16>,
    pub dc: Option<u16>,
    pub pc: Option<u16>,
    pub rt: Option<u16>,
    pub ttfb: Option<u16>,
    pub tti: Option<u16>,
}

fn connect_options(config: &DatabaseConfig) -> MySqlConnectOptions {
    MySqlConnectOptions::new()
        .host(&config.host)
        .port(config.port)
        .username(&config.user)
        .password(&config.password)
        .database(&config.name)
}

fn pool_options() -> MySqlPoolOptions {
    // Fail requests quickly, rather than queue them, if the database is down.
    MySqlPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
}

/// Milliseconds since the Unix epoch, as the tables store times.
pub fn now() -> u64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after 1970");
    u64::try_from(elapsed.as_millis()).expect("milliseconds fit in u64")
}

fn new_device_id() -> String {
    rand::rng()
        .sample_iter(Alphanumeric)
        .take(10)
        .map(char::from)
        .collect()
}

fn is_duplicate(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(sqlx::error::DatabaseError::is_unique_violation)
}

/// The longest prefix of `text` that fits a `VARCHAR(max_chars)` column.
fn fit(text: &str, max_chars: usize) -> &str {
    text.char_indices()
        .nth(max_chars)
        .map_or(text, |(end, _)| &text[..end])
}

/// The longest prefix of `text`, in whole characters, of at most `max_bytes`.
fn fit_bytes(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let end = (0..=max_bytes)
        .rev()
        .find(|&end| text.is_char_boundary(end))
        .unwrap_or(0);
    &text[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_times_are_never_repeated() {
        let clock = RowClock::default();
        assert_eq!(clock.next(100), 100);
        assert_eq!(clock.next(100), 101);
        assert_eq!(clock.next(100), 102);
        // The clock went backwards, or a retry asked for an earlier time.
        assert_eq!(clock.next(50), 103);
        assert_eq!(clock.next(200), 200);
    }

    #[test]
    fn fits_text_to_columns() {
        assert_eq!(fit("short", 30), "short");
        assert_eq!(fit("abcdef", 3), "abc");
        assert_eq!(fit("ééé", 2), "éé");
        assert_eq!(fit_bytes("abc", 255), "abc");
        assert_eq!(fit_bytes("aé", 2), "a");
        assert_eq!(fit_bytes("aéb", 3), "aé");
    }

    #[test]
    fn normalizes_integer_display_widths() {
        assert_eq!(
            normalize_column_type("bigint(20) unsigned"),
            "bigint unsigned"
        );
        assert_eq!(
            normalize_column_type("SMALLINT(5) UNSIGNED"),
            "smallint unsigned"
        );
        assert_eq!(
            normalize_column_type("tinyint unsigned"),
            "tinyint unsigned"
        );
        assert_eq!(normalize_column_type("varchar(30)"), "varchar(30)");
        assert_eq!(normalize_column_type("json"), "json");
    }

    #[test]
    fn device_ids_are_ten_letters_and_digits() {
        let id = new_device_id();
        assert_eq!(id.len(), 10);
        assert!(id.bytes().all(|b| b.is_ascii_alphanumeric()));
        assert_ne!(id, new_device_id());
    }
}
