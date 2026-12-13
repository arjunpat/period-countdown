//! Signing in with Google.
//!
//! account.periods.io sends visitors through Google's OAuth flow and gets back
//! an access token, which it passes to `/v4/login`. The server asks Google
//! whose token it is.

use std::time::Duration;

use serde_json::Value;

use crate::{db::Profile, js};

#[derive(Debug)]
pub struct Google {
    client: reqwest::Client,
    userinfo_url: String,
}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct GoogleError(#[from] reqwest::Error);

impl Google {
    /// `userinfo_url` is Google's `OpenID` userinfo endpoint, or a stand-in in tests.
    pub fn new(userinfo_url: String) -> Self {
        // Mozilla's root certificates are built in, so the server doesn't
        // depend on the operating system's (possibly outdated) certificates.
        let roots = webpki_root_certs::TLS_SERVER_ROOT_CERTS
            .iter()
            .map(|cert| reqwest::Certificate::from_der(cert).expect("bundled roots are valid"));
        let client = reqwest::Client::builder()
            .tls_certs_only(roots)
            .timeout(Duration::from_secs(10))
            .build()
            .expect("the HTTP client's settings are valid");
        Self {
            client,
            userinfo_url,
        }
    }

    /// The Google account an access token belongs to, or `None` if Google
    /// doesn't accept the token or the account's email isn't verified.
    pub async fn profile(&self, access_token: &str) -> Result<Option<Profile>, GoogleError> {
        let info: Value = self
            .client
            .get(&self.userinfo_url)
            .bearer_auth(access_token)
            .send()
            .await?
            .json()
            .await?;
        Ok(profile(&info))
    }
}

/// Reads Google's userinfo response, such as
/// `{"email": "...", "email_verified": true, "given_name": "...", ...}`, or
/// `{"error": "invalid_request", ...}` for a bad token.
fn profile(info: &Value) -> Option<Profile> {
    let field = |name: &str| info.get(name).and_then(Value::as_str).map(str::to_owned);
    let verified = info.get("email_verified").is_some_and(js::truthy);
    let failed = info.get("error").is_some_and(js::truthy);
    if !verified || failed {
        return None;
    }
    Some(Profile {
        email: field("email")?,
        first_name: field("given_name"),
        last_name: field("family_name"),
        picture: field("picture"),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn builds_a_client() {
        Google::new(crate::config::GOOGLE_USERINFO_URL.to_owned());
    }

    #[test]
    fn reads_verified_profiles() {
        let info = json!({
            "sub": "1", "email": "a@example.com", "email_verified": true,
            "given_name": "Ada", "family_name": "Lovelace", "picture": "https://example.com/a.png",
        });
        assert_eq!(
            profile(&info),
            Some(Profile {
                email: "a@example.com".to_owned(),
                first_name: Some("Ada".to_owned()),
                last_name: Some("Lovelace".to_owned()),
                picture: Some("https://example.com/a.png".to_owned()),
            })
        );
        let no_family_name =
            json!({"email": "a@example.com", "email_verified": true, "given_name": "Ada"});
        assert_eq!(profile(&no_family_name).unwrap().last_name, None);
    }

    #[test]
    fn rejects_unverified_and_failed_lookups() {
        assert_eq!(
            profile(&json!({"email": "a@example.com", "email_verified": false})),
            None
        );
        assert_eq!(profile(&json!({"email": "a@example.com"})), None);
        assert_eq!(profile(&json!({"error": "invalid_request"})), None);
        assert_eq!(profile(&json!({"email_verified": true})), None);
    }
}
