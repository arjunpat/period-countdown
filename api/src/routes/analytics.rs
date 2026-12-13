//! Usage data the countdown page sends: page views, errors, notifications.

use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, FromRequestParts, State},
    http::request::Parts,
};
use indexmap::IndexMap;
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    AppState,
    body::JsonBody,
    db::{Hit, Timings},
    error::AppResult,
    js, response,
    session::Device,
};

/// `POST /v4/thanks` (named so ad blockers leave it alone): records a page
/// view.
///
/// ```json
/// {
///   "pathname": "/", "referrer": "https://www.google.com/", "school": "mvhs",
///   "version": "4.2.2", "period": "Period 6",
///   "dns": 0, "dc": 1371, "pc": 1774, "rt": 233, "ttfb": 392, "tti": 1062,
///   "user_theme": 3, "user_period": "Math"
/// }
/// ```
///
/// The timings are in milliseconds; `user_theme` and `user_period` are
/// optional. Invalid fields are reported as
/// `{"params": {"dc": {"value_sent": 1.5, "issue": "Invalid value"}}}`.
pub async fn thanks(
    State(state): State<AppState>,
    device: Device,
    ClientIp(ip): ClientIp,
    body: JsonBody,
) -> AppResult {
    let hit = match page_view(&body, &device.id, ip.as_deref()) {
        Ok(hit) => hit,
        Err(issues) => return Ok(response::error(json!({ "params": issues }))),
    };
    state.db.insert_hit(&hit).await?;
    Ok(response::ok())
}

/// A field that failed validation.
#[derive(Debug, Serialize)]
struct Issue<'a> {
    /// Absent when the field was missing.
    #[serde(skip_serializing_if = "Option::is_none")]
    value_sent: Option<&'a Value>,
    issue: &'static str,
}

/// Validates a page view. Text fields must be strings. Timings must be
/// integers, as numbers or strings of digits (an array counts as its first
/// element); values out of range are stored as `NULL`.
fn page_view<'a>(
    body: &'a JsonBody,
    device_id: &'a str,
    ip: Option<&'a str>,
) -> Result<Hit<'a>, IndexMap<&'static str, Issue<'a>>> {
    let mut issues = IndexMap::new();
    let mut invalid = |field: &'static str| {
        issues.insert(
            field,
            Issue {
                value_sent: body.0.get(field),
                issue: "Invalid value",
            },
        );
    };

    let mut text = |field| {
        let text = body.get(field).as_str();
        if text.is_none() {
            invalid(field);
        }
        text.unwrap_or_default()
    };
    let pathname = text("pathname");
    let referrer = text("referrer");
    let school = text("school");
    let version = text("version");
    let period = text("period");

    let mut int = |field| {
        let value = js::lenient_int(body.get(field));
        if value.is_none() {
            invalid(field);
        }
        value.flatten()
    };
    let timing = |value: Option<i64>| value.and_then(|value| u16::try_from(value).ok());
    let timings = Timings {
        dns: timing(int("dns")),
        dc: timing(int("dc")),
        pc: timing(int("pc")),
        rt: timing(int("rt")),
        ttfb: timing(int("ttfb")),
        tti: timing(int("tti")),
    };

    // Optional, and falsy values (0, "") are stored as NULL.
    let user_theme = match body.0.get("user_theme") {
        None => None,
        Some(value) => match js::lenient_int(value) {
            None => {
                invalid("user_theme");
                None
            }
            Some(theme) => theme
                .filter(|_| js::truthy(value))
                .and_then(|theme| u8::try_from(theme).ok()),
        },
    };
    let user_period = match body.0.get("user_period") {
        None => None,
        Some(Value::String(period)) => Some(period.as_str()).filter(|period| !period.is_empty()),
        Some(_) => {
            invalid("user_period");
            None
        }
    };

    if !issues.is_empty() {
        return Err(issues);
    }
    Ok(Hit {
        device_id,
        ip,
        pathname,
        referrer,
        version,
        school,
        period,
        timings,
        user_theme,
        user_period,
    })
}

/// `POST /v4/thanks-again`: records that the visitor left the page.
pub async fn thanks_again(State(state): State<AppState>, device: Device) -> AppResult {
    state.db.record_leave(&device.id).await?;
    Ok(response::ok())
}

/// Error reports longer than this (in UTF-16 code units) are dropped.
const MAX_ERROR_LENGTH: usize = 4000;

/// `POST /v4/error`: stores an error report (any JSON) from a frontend.
/// Reports that are too long are acknowledged with `"error_too_long"` and
/// dropped.
pub async fn error(State(state): State<AppState>, device: Device, body: JsonBody) -> AppResult {
    let report = body.0.to_string();
    if js::length(&report) > MAX_ERROR_LENGTH {
        return Ok(response::success("error_too_long"));
    }
    state.db.insert_error(&device.id, &report).await?;
    Ok(response::ok())
}

/// `POST /v4/notif-on`: records that the device turned on notifications;
/// `already_on` if it had.
pub async fn notif_on(State(state): State<AppState>, device: Device) -> AppResult {
    Ok(if state.db.enable_notifications(&device.id).await? {
        response::ok()
    } else {
        response::error("already_on")
    })
}

/// The visitor's address: `X-Forwarded-For` (set by the proxy in front of
/// the server), or the connection's address.
///
/// api.periods.io isn't behind Cloudflare's proxy, so nginx's
/// `X-Forwarded-For` is the visitor's own address. Behind Cloudflare it
/// would be Cloudflare's, and the visitor's would be in `CF-Connecting-IP`.
pub struct ClientIp(Option<String>);

impl<S: Sync> FromRequestParts<S> for ClientIp {
    type Rejection = std::convert::Infallible;

    fn from_request_parts(
        parts: &mut Parts,
        _: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(Ok(Self::from_headers(parts)))
    }
}

impl ClientIp {
    fn from_headers(parts: &Parts) -> Self {
        let forwarded: Vec<&str> = parts
            .headers
            .get_all("x-forwarded-for")
            .iter()
            .filter_map(|value| value.to_str().ok())
            .collect();
        if !forwarded.is_empty() {
            return Self(Some(forwarded.join(", ")));
        }
        let connection = parts.extensions.get::<ConnectInfo<SocketAddr>>();
        Self(connection.map(|ConnectInfo(address)| address.ip().to_string()))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn body(patch: &Value) -> JsonBody {
        let mut body = json!({
            "pathname": "/", "referrer": "", "school": "mvhs", "version": "4.2.2",
            "period": "Period 1", "dns": 0, "dc": 10, "pc": 20, "rt": 5, "ttfb": 3, "tti": 9,
        });
        for (key, value) in patch.as_object().unwrap() {
            if value == &json!("<missing>") {
                body.as_object_mut().unwrap().remove(key);
            } else {
                body[key] = value.clone();
            }
        }
        JsonBody(body)
    }

    fn issues(patch: &Value) -> Value {
        let body = body(patch);
        match page_view(&body, "device", None) {
            Ok(_) => Value::Null,
            Err(issues) => serde_json::to_value(issues).unwrap(),
        }
    }

    #[test]
    fn accepts_page_views() {
        let body = body(&json!({"dc": "12", "user_theme": 3, "user_period": "Math"}));
        let hit = page_view(&body, "device", Some("1.2.3.4")).unwrap();
        assert_eq!(hit.timings.dc, Some(12));
        assert_eq!(hit.user_theme, Some(3));
        assert_eq!(hit.user_period, Some("Math"));
        assert_eq!(hit.ip, Some("1.2.3.4"));
    }

    #[test]
    fn reports_invalid_fields_in_order() {
        assert_eq!(
            issues(&json!({"pathname": 5, "school": null, "dc": "x", "period": "<missing>"})),
            json!({
                "pathname": {"value_sent": 5, "issue": "Invalid value"},
                "school": {"value_sent": null, "issue": "Invalid value"},
                "period": {"issue": "Invalid value"},
                "dc": {"value_sent": "x", "issue": "Invalid value"},
            })
        );
        assert_eq!(
            issues(&json!({"user_theme": null})),
            json!({"user_theme": {"value_sent": null, "issue": "Invalid value"}})
        );
        assert_eq!(issues(&json!({"dc": 1.5}))["dc"]["value_sent"], json!(1.5));
    }

    #[test]
    fn stores_null_for_values_that_do_not_fit() {
        let body =
            body(&json!({"dc": 70000, "pc": -5, "rt": "99999999999999999999", "user_theme": 300}));
        let hit = page_view(&body, "device", None).unwrap();
        assert_eq!(
            (hit.timings.dc, hit.timings.pc, hit.timings.rt),
            (None, None, None)
        );
        assert_eq!(hit.user_theme, None);
    }

    #[test]
    fn stores_null_for_falsy_optional_fields() {
        let body = body(&json!({"user_theme": 0, "user_period": ""}));
        let hit = page_view(&body, "device", None).unwrap();
        assert_eq!((hit.user_theme, hit.user_period), (None, None));
    }
}
