//! Usage reports for the admin pages on account.periods.io. Only signed-in
//! users listed in `ADMIN_EMAILS` can see them; everyone else gets
//! `admin_only`.

use std::{collections::HashMap, time::Instant};

use axum::{
    Router,
    extract::{Path, Query, Request, State},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Serialize, Serializer};
use serde_json::{Map, Value};
use sqlx::{AssertSqlSafe, Decode, MySql, MySqlPool, Type, mysql::MySqlRow};

use crate::{AppState, error::AppError, error::AppResult, js, response, session::Device};

pub fn router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/bucket/{table}", get(bucket))
        .route("/analytics", get(analytics))
        .fallback(response::not_found)
        .method_not_allowed_fallback(response::not_found)
        .layer(middleware::from_fn_with_state(state, require_admin))
}

async fn require_admin(
    State(state): State<AppState>,
    device: Device,
    request: Request,
    next: Next,
) -> Response {
    match state.db.registered_email(&device.id).await {
        Ok(Some(email)) if state.is_admin(&email) => next.run(request).await,
        Ok(_) => response::error("admin_only"),
        Err(error) => AppError::from(error).into_response(),
    }
}

/// A time range from `?from=...&to=...` (milliseconds since the epoch).
fn param(query: &HashMap<String, String>, name: &str) -> Option<i64> {
    query.get(name).and_then(|value| js::parse_int(value))
}

/// The most buckets one request can ask for.
const MAX_BUCKETS: i64 = 10_000;

/// `GET /v4/admin/bucket/{table}?from=...&to=...&buckets=...`: how many rows
/// of `hits`, `events` or `users` were created in each of `buckets` equal
/// intervals from `from` to `to`:
/// `{"analysis_time": 3, "buckets": {"<interval start>": count, ...}, "table": "hits"}`.
async fn bucket(
    State(state): State<AppState>,
    Path(table): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> AppResult {
    let started = Instant::now();
    let table = match table.as_str() {
        "hits" => "hits",
        "events" => "events",
        "users" => "users",
        _ => return Ok(response::error("not_allowed")),
    };
    let (Some(from), Some(to), Some(count)) = (
        param(&query, "from"),
        param(&query, "to"),
        param(&query, "buckets"),
    ) else {
        return Ok(response::error("bad_data"));
    };
    let Some(size) = bucket_size(from, to, count) else {
        return Ok(response::error("bad_data"));
    };

    let times: Vec<u64> = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT time FROM {table} WHERE time > ? AND time < ? ORDER BY time ASC"
    )))
    .bind(from)
    .bind(to)
    .fetch_all(state.db.pool())
    .await?;

    Ok(response::success(BucketReport {
        buckets: count_by_bucket(&times, from, to, size),
        analysis_time: started.elapsed().as_millis(),
        table,
    }))
}

#[derive(Serialize)]
struct BucketReport {
    analysis_time: u128,
    /// Interval start (milliseconds, as a string) to row count, in order.
    buckets: Map<String, Value>,
    table: &'static str,
}

/// The width of each bucket: the range divided by the count, rounded. `None`
/// if that's less than 1 ms or makes too many buckets.
fn bucket_size(from: i64, to: i64, count: i64) -> Option<i64> {
    if count < 1 || to <= from {
        return None;
    }
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let size = ((to - from) as f64 / count as f64).round() as i64;
    (size >= 1 && (to - from) / size < MAX_BUCKETS).then_some(size)
}

/// Counts sorted `times` into buckets of `size` starting at `from`, up to and
/// including the bucket containing `to`.
fn count_by_bucket(times: &[u64], from: i64, to: i64, size: i64) -> Map<String, Value> {
    let mut times = times.iter().map(|&time| i128::from(time)).peekable();
    let mut buckets = Map::new();
    let mut start = i128::from(from);
    while start <= i128::from(to) {
        let end = start + i128::from(size);
        let mut count = 0_u64;
        while times.next_if(|&time| time < end).is_some() {
            count += 1;
        }
        buckets.insert(start.to_string(), count.into());
        start = end;
    }
    buckets
}

/// `GET /v4/admin/analytics?from=...&to=...`: a summary of usage in a time
/// range, with all-time totals.
async fn analytics(
    State(state): State<AppState>,
    Query(query): Query<HashMap<String, String>>,
) -> AppResult {
    let started = Instant::now();
    let (Some(from), Some(to)) = (param(&query, "from"), param(&query, "to")) else {
        return Ok(response::error("bad_data"));
    };
    let reports = Reports {
        pool: state.db.pool(),
        from,
        to,
    };
    let mut analytics = reports.run().await?;
    analytics.analysis_time = started.elapsed().as_millis();
    Ok(response::success(analytics))
}

#[derive(Serialize)]
struct Analytics {
    hits: HitStats,
    devices: DeviceStats,
    errors: Vec<ErrorRow>,
    events: EventStats,
    users: UserStats,
    totals: Totals,
    analysis_time: u128,
}

#[derive(Serialize)]
struct HitStats {
    count: i64,
    hits_from_users: i64,
    version: Vec<Popular<Option<String>>>,
    ip: Vec<Popular<Option<String>>>,
    pathname: Vec<Popular<Option<String>>>,
    referrer: Vec<Popular<Option<String>>>,
    school: Vec<Popular<Option<String>>>,
    period: Vec<Popular<Option<String>>>,
    user_theme: Vec<Popular<Option<u8>>>,
    user_period: Vec<Popular<Option<String>>>,
    dc: ColumnStats,
    pc: ColumnStats,
    rt: ColumnStats,
    dns: ColumnStats,
    tti: ColumnStats,
    ttfb: ColumnStats,
    unique_devices: i64,
    unique_users: Vec<UserRow>,
    top_devices: Vec<TopDevice>,
}

#[derive(Serialize)]
struct DeviceStats {
    count: i64,
    count_registered: i64,
    platform: Vec<Popular<Option<String>>>,
    browser: Vec<Popular<Option<String>>>,
}

#[derive(Serialize)]
struct EventStats {
    count: i64,
    upt_pref: i64,
    notif_on: i64,
}

#[derive(Serialize)]
struct UserStats {
    list: Vec<UserRow>,
    theme: Vec<Popular<Option<u8>>>,
    school: Vec<Popular<Option<String>>>,
}

#[derive(Serialize)]
struct Totals {
    devices: DeviceTotals,
    users: UserTotals,
    hits: i64,
    errors: i64,
    events: i64,
}

#[derive(Serialize)]
struct DeviceTotals {
    count: i64,
    registered: i64,
    platform: Vec<Popular<Option<String>>>,
    browser: Vec<Popular<Option<String>>>,
}

#[derive(Serialize)]
struct UserTotals {
    count: i64,
    theme: Vec<Popular<Option<u8>>>,
    school: Vec<Popular<Option<String>>>,
}

/// A value and how many rows have it.
#[derive(Serialize, sqlx::FromRow)]
struct Popular<T> {
    value: T,
    count: i64,
}

#[derive(Serialize, sqlx::FromRow)]
struct ColumnStats {
    max: Option<u16>,
    min: Option<u16>,
    /// MySQL averages whole numbers as a decimal with 4 places, such as
    /// `182.2727`. It's read as text so that it's sent as that decimal.
    #[serde(serialize_with = "decimal")]
    avg: Option<String>,
    #[serde(serialize_with = "float")]
    std: Option<f64>,
}

/// A decimal read as text, sent as a number.
#[allow(clippy::ref_option)] // The signature `serialize_with` requires.
fn decimal<S: Serializer>(value: &Option<String>, serializer: S) -> Result<S::Ok, S::Error> {
    float(
        &value.as_deref().and_then(|text| text.parse().ok()),
        serializer,
    )
}

/// A float, written as JavaScript writes numbers.
#[allow(clippy::ref_option)] // The signature `serialize_with` requires.
fn float<S: Serializer>(value: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error> {
    value.map(js::number).serialize(serializer)
}

/// A row of `users`. The JSON columns are sent as text.
#[derive(Serialize, sqlx::FromRow)]
struct UserRow {
    email: String,
    time: Option<u64>,
    first_name: Option<String>,
    last_name: Option<String>,
    profile_pic: Option<String>,
    school: Option<String>,
    theme: Option<u8>,
    period_names: Option<String>,
    rooms: Option<String>,
}

const USER_COLUMNS: &str = "email, time, first_name, last_name, profile_pic, school, theme, \
    CAST(period_names AS CHAR) AS period_names, CAST(rooms AS CHAR) AS rooms";

#[derive(Serialize, sqlx::FromRow)]
struct ErrorRow {
    db_id: u16,
    time: Option<u64>,
    device_id: Option<String>,
    error: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
struct TopDevice {
    device_id: Option<String>,
    platform: Option<String>,
    browser: Option<String>,
    count: i64,
    first_name: Option<String>,
    last_name: Option<String>,
    registered_to: Option<String>,
}

/// The queries behind `/v4/admin/analytics`, for rows created in `from..to`
/// (both exclusive).
struct Reports<'a> {
    pool: &'a MySqlPool,
    from: i64,
    to: i64,
}

impl Reports<'_> {
    async fn run(&self) -> sqlx::Result<Analytics> {
        Ok(Analytics {
            hits: self.hits().await?,
            devices: self.devices().await?,
            errors: self.errors().await?,
            events: self.events().await?,
            users: self.users().await?,
            totals: self.totals().await?,
            analysis_time: 0,
        })
    }

    async fn hits(&self) -> sqlx::Result<HitStats> {
        Ok(HitStats {
            count: self
                .count("SELECT COUNT(*) FROM hits WHERE time > ? AND time < ?")
                .await?,
            hits_from_users: self
                .count(
                    "SELECT COUNT(*) FROM hits WHERE time > ? AND time < ? AND device_id IN \
                 (SELECT device_id FROM devices WHERE registered_to IS NOT NULL)",
                )
                .await?,
            version: self.popular("hits", "version", 10).await?,
            ip: self.popular("hits", "ip", 20).await?,
            pathname: self.popular("hits", "pathname", 10).await?,
            referrer: self.popular("hits", "referrer", 10).await?,
            school: self.popular("hits", "school", 20).await?,
            period: self.popular("hits", "period", 30).await?,
            user_theme: self.popular("hits", "user_theme", 10).await?,
            user_period: self.popular("hits", "user_period", 10).await?,
            dc: self.column_stats("dc").await?,
            pc: self.column_stats("pc").await?,
            rt: self.column_stats("rt").await?,
            dns: self.column_stats("dns").await?,
            tti: self.column_stats("tti").await?,
            ttfb: self.column_stats("ttfb").await?,
            unique_devices: self
                .count("SELECT COUNT(DISTINCT device_id) FROM hits WHERE time > ? AND time < ?")
                .await?,
            unique_users: self
                .rows(AssertSqlSafe(format!(
                    "SELECT {USER_COLUMNS} FROM users WHERE email IN \
                 (SELECT registered_to FROM devices WHERE device_id IN \
                 (SELECT device_id FROM hits WHERE time > ? AND time < ?))"
                )))
                .await?,
            top_devices: self
                .rows(
                    "SELECT a.device_id, b.platform, b.browser, COUNT(a.device_id) AS count, \
                    b.first_name, b.last_name, b.registered_to \
                 FROM hits a LEFT JOIN \
                    (SELECT c.device_id, c.registered_to, c.platform, c.browser, \
                        d.first_name, d.last_name \
                     FROM devices c LEFT JOIN users d ON c.registered_to = d.email) b \
                    ON a.device_id = b.device_id \
                 WHERE time > ? AND time < ? \
                 GROUP BY a.device_id ORDER BY count DESC, a.device_id LIMIT 10",
                )
                .await?,
        })
    }

    async fn devices(&self) -> sqlx::Result<DeviceStats> {
        Ok(DeviceStats {
        count: self.count("SELECT COUNT(*) FROM devices WHERE time > ? AND time < ?").await?,
        count_registered: self
            .count(
                "SELECT COUNT(*) FROM devices WHERE time_registered > ? AND time_registered < ?",
            )
            .await?,
        platform: self.popular("devices", "platform", 18).await?,
        browser: self.popular("devices", "browser", 18).await?,
        })
    }

    async fn errors(&self) -> sqlx::Result<Vec<ErrorRow>> {
        self.rows("SELECT db_id, time, device_id, error FROM errors WHERE time > ? AND time < ?")
            .await
    }

    async fn events(&self) -> sqlx::Result<EventStats> {
        Ok(EventStats {
        count: self.count("SELECT COUNT(*) FROM events WHERE time > ? AND time < ?").await?,
        upt_pref: self
            .count("SELECT COUNT(*) FROM events WHERE event = 'upt_pref' AND time > ? AND time < ?")
            .await?,
        notif_on: self
            .count("SELECT COUNT(*) FROM events WHERE event = 'notif_on' AND time > ? AND time < ?")
            .await?,
        })
    }

    async fn users(&self) -> sqlx::Result<UserStats> {
        Ok(UserStats {
            list: self
                .rows(AssertSqlSafe(format!(
                    "SELECT {USER_COLUMNS} FROM users WHERE time > ? AND time < ?"
                )))
                .await?,
            theme: self.popular("users", "theme", 18).await?,
            school: self.popular("users", "school", 18).await?,
        })
    }

    async fn totals(&self) -> sqlx::Result<Totals> {
        Ok(Totals {
            devices: DeviceTotals {
                count: self.total("SELECT COUNT(*) FROM devices").await?,
                registered: self
                    .total("SELECT COUNT(*) FROM devices WHERE registered_to IS NOT NULL")
                    .await?,
                platform: self.popular_all_time("devices", "platform").await?,
                browser: self.popular_all_time("devices", "browser").await?,
            },
            users: UserTotals {
                count: self.total("SELECT COUNT(*) FROM users").await?,
                theme: self.popular_all_time("users", "theme").await?,
                school: self.popular_all_time("users", "school").await?,
            },
            hits: self.total("SELECT COUNT(*) FROM hits").await?,
            errors: self.total("SELECT COUNT(*) FROM errors").await?,
            events: self.total("SELECT COUNT(*) FROM events").await?,
        })
    }

    /// A count, for a query taking `from` and `to`.
    async fn count(&self, sql: &'static str) -> sqlx::Result<i64> {
        sqlx::query_scalar(sql)
            .bind(self.from)
            .bind(self.to)
            .fetch_one(self.pool)
            .await
    }

    /// A count over all time.
    async fn total(&self, sql: &'static str) -> sqlx::Result<i64> {
        sqlx::query_scalar(sql).fetch_one(self.pool).await
    }

    /// Rows, for a query taking `from` and `to`.
    async fn rows<T>(&self, sql: impl sqlx::SqlSafeStr) -> sqlx::Result<Vec<T>>
    where
        T: for<'r> sqlx::FromRow<'r, MySqlRow> + Send + Unpin,
    {
        sqlx::query_as(sql)
            .bind(self.from)
            .bind(self.to)
            .fetch_all(self.pool)
            .await
    }

    /// The most common values of a column among rows created in the range.
    /// Ties are in order of value, so reports are repeatable.
    async fn popular<T>(
        &self,
        table: &str,
        column: &str,
        limit: u32,
    ) -> sqlx::Result<Vec<Popular<T>>>
    where
        T: for<'r> Decode<'r, MySql> + Type<MySql> + Send + Unpin,
    {
        self.rows(AssertSqlSafe(format!(
            "SELECT {column} AS value, COUNT(*) AS count FROM {table} \
             WHERE time > ? AND time < ? GROUP BY value ORDER BY count DESC, value LIMIT {limit}"
        )))
        .await
    }

    /// The 18 most common values of a column over all time.
    async fn popular_all_time<T>(&self, table: &str, column: &str) -> sqlx::Result<Vec<Popular<T>>>
    where
        T: for<'r> Decode<'r, MySql> + Type<MySql> + Send + Unpin,
    {
        sqlx::query_as(AssertSqlSafe(format!(
            "SELECT {column} AS value, COUNT(*) AS count FROM {table} \
             GROUP BY value ORDER BY count DESC, value LIMIT 18"
        )))
        .fetch_all(self.pool)
        .await
    }

    /// Maximum, minimum, mean and standard deviation of a `hits` timing.
    async fn column_stats(&self, column: &str) -> sqlx::Result<ColumnStats> {
        sqlx::query_as(AssertSqlSafe(format!(
            "SELECT MAX({column}) AS max, MIN({column}) AS min, \
                CAST(AVG({column}) AS CHAR) AS avg, STD({column}) AS std \
             FROM hits WHERE time > ? AND time < ?"
        )))
        .bind(self.from)
        .bind(self.to)
        .fetch_one(self.pool)
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_buckets() {
        assert_eq!(bucket_size(0, 100, 10), Some(10));
        assert_eq!(bucket_size(0, 100, 3), Some(33));
        assert_eq!(bucket_size(0, 100, 0), None);
        assert_eq!(bucket_size(100, 100, 1), None);
        assert_eq!(bucket_size(100, 0, 1), None);
        // Intervals under half a millisecond round to zero.
        assert_eq!(bucket_size(0, 10, 30), None);
        assert_eq!(bucket_size(0, 1_000_000, 1_000_000), None);
    }

    #[test]
    fn counts_rows_into_buckets() {
        let buckets = count_by_bucket(&[1, 5, 10, 11, 29, 30], 0, 30, 10);
        let buckets: Vec<_> = buckets
            .iter()
            .map(|(key, count)| (key.as_str(), count.as_u64().unwrap()))
            .collect();
        assert_eq!(buckets, [("0", 2), ("10", 2), ("20", 1), ("30", 1)]);
    }
}
