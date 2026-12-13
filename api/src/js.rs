//! JavaScript's rules, where the API's contract is defined by them.
//!
//! The frontends are JavaScript, and some of what the API accepts is defined
//! in its terms: length limits count UTF-16 code units, as `text.length`
//! does; "falsy" values (`0`, `""`, `null`) count as absent; query
//! parameters are read with `parseInt`; and numbers are written as
//! `JSON.stringify` writes them.

use serde_json::Value;

/// JavaScript truthiness: `false`, `0`, `""` and `null` are falsy;
/// everything else, including empty arrays and objects, is truthy.
pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `text.length` in JavaScript: the length in UTF-16 code units.
pub fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `String(value)`, for the values JSON can hold. Arrays join their elements
/// with commas, as `Array.prototype.join` does.
pub fn to_string(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(value) => value.to_string(),
        Value::Number(number) => number_to_string(number),
        Value::String(text) => text.clone(),
        Value::Array(items) => join(items),
        Value::Object(_) => "[object Object]".to_owned(),
    }
}

/// `items.join(',')`: `null` elements become empty strings.
pub fn join(items: &[Value]) -> String {
    items
        .iter()
        .map(|item| match item {
            Value::Null => String::new(),
            item => to_string(item),
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// A number as `JSON.stringify` writes it: whole numbers have no fraction,
/// so `1371.0` is sent as `1371`. Infinities and NaN become `null`.
pub fn number(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 1e18 {
        // Exact: the value is whole and fits an `i64`.
        #[allow(clippy::cast_possible_truncation)]
        return Value::from(value as i64);
    }
    Value::from(value)
}

/// `String(number)`. Exact for integers below 10^21, which is all this
/// server needs; other numbers use Rust's formatting.
fn number_to_string(number: &serde_json::Number) -> String {
    if let Some(float) = number.as_f64().filter(|_| number.is_f64())
        && float.fract() == 0.0
        && float.abs() < 1e21
    {
        // Integral floats such as `2.0` print without the fraction. The
        // cast is exact: the value is integral and below 2^70.
        #[allow(clippy::cast_possible_truncation)]
        return (float as i128).to_string();
    }
    number.to_string()
}

/// `parseInt(text, 10)`: optional leading whitespace and sign, then as many
/// digits as there are. `None` where JavaScript gives `NaN` (or the result
/// doesn't fit an `i64`).
pub fn parse_int(text: &str) -> Option<i64> {
    let text = text.trim_start();
    let (negative, rest) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let magnitude: i64 = rest[..digits].parse().ok()?;
    Some(if negative { -magnitude } else { magnitude })
}

/// Reads an integer field leniently: a number, or a string of digits, with an
/// optional sign (`12`, `"007"`, `"+5"`, `2.0`); an array counts as its first
/// element. Returns the integer, or `Some(None)` for one too large for an
/// `i64`; `None` means the value isn't an integer (`1.5`, `" 5"`, `null`).
#[allow(clippy::option_option)]
pub fn lenient_int(value: &Value) -> Option<Option<i64>> {
    let text = match value {
        Value::Array(items) => match items.first() {
            Some(Value::Null) | None => String::new(),
            Some(first) => to_string(first),
        },
        Value::Null => String::new(),
        value => to_string(value),
    };
    let digits = text.strip_prefix(['-', '+']).unwrap_or(&text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(text.trim_start_matches('+').parse().ok())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn numbers_are_written_as_javascript_writes_them() {
        let written = |value: f64| number(value).to_string();
        assert_eq!(written(1371.0), "1371");
        assert_eq!(written(-0.0), "0");
        assert_eq!(written(182.2727), "182.2727");
        assert_eq!(written(0.471_404_520_791_031_7), "0.4714045207910317");
        assert_eq!(written(f64::NAN), "null");
        assert_eq!(written(f64::INFINITY), "null");
    }

    #[test]
    fn truthiness() {
        for value in [json!(null), json!(false), json!(0), json!(0.0), json!("")] {
            assert!(!truthy(&value), "{value}");
        }
        for value in [
            json!(true),
            json!(1),
            json!(-1.5),
            json!("0"),
            json!([]),
            json!({}),
        ] {
            assert!(truthy(&value), "{value}");
        }
    }

    #[test]
    fn utf16_length() {
        assert_eq!(length("Math"), 4);
        assert_eq!(length("é"), 1);
        assert_eq!(length("📚"), 2);
    }

    #[test]
    fn join_like_javascript() {
        assert_eq!(
            join(&[json!("chrome"), json!("edge_chromium")]),
            "chrome,edge_chromium"
        );
        assert_eq!(
            join(&[json!(null), json!(1), json!(2.0), json!(true)]),
            ",1,2,true"
        );
        assert_eq!(join(&[json!([1, 2]), json!({})]), "1,2,[object Object]");
        assert_eq!(join(&[]), "");
    }

    #[test]
    fn parse_int_like_javascript() {
        assert_eq!(parse_int("1700000000000"), Some(1_700_000_000_000));
        assert_eq!(parse_int("  -42abc"), Some(-42));
        assert_eq!(parse_int("+7"), Some(7));
        assert_eq!(parse_int("12.9"), Some(12));
        assert_eq!(parse_int("abc"), None);
        assert_eq!(parse_int(""), None);
        assert_eq!(parse_int("-"), None);
    }

    #[test]
    fn reads_integers_leniently() {
        for (value, expected) in [
            (json!(10), Some(Some(10))),
            (json!("12"), Some(Some(12))),
            (json!("007"), Some(Some(7))),
            (json!("+5"), Some(Some(5))),
            (json!(-5), Some(Some(-5))),
            (json!(2.0), Some(Some(2))),
            (json!([1]), Some(Some(1))),
            (json!([1, "x"]), Some(Some(1))),
            (json!("99999999999999999999"), Some(None)),
            (json!(1.5), None),
            (json!(1e21), None),
            (json!(null), None),
            (json!(true), None),
            (json!(["x", 1]), None),
            (json!([]), None),
            (json!({}), None),
            (json!(" 5"), None),
        ] {
            assert_eq!(lenient_int(&value), expected, "{value}");
        }
    }
}
