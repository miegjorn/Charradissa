//! Bearer authentication for Farga requests (Charradissa#61; miegjorn/Farga#19, Caissa#80).
//!
//! Farga compares `Authorization: Bearer <token>` against its own `FARGA_WRITE_TOKEN`. The token
//! comes from the `FARGA_AUTH_TOKEN` env var, which the chart fills from a k8s Secret
//! (`optional: true`). No env var, or a blank one, means no header, so requests go out exactly as
//! before while Farga runs in `FARGA_AUTH_MODE=off`.
//!
//! Same contract as `caissa_core::farga_auth` and `corrier_core::farga_auth`. The token is never
//! logged, and `reqwest` marks the header sensitive so it is redacted from Debug output.

/// Environment variable carrying the Farga write token.
pub const ENV_TOKEN: &str = "FARGA_AUTH_TOKEN";

/// The configured token, if the env var is set to a non-blank value.
pub fn token() -> Option<String> {
    clean(std::env::var(ENV_TOKEN).ok().as_deref())
}

fn clean(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim).filter(|t| !t.is_empty()).map(str::to_string)
}

/// Attach `Authorization: Bearer <token>` to a Farga request when a token is configured.
pub fn authorize(req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
    authorize_with(req, token().as_deref())
}

fn authorize_with(req: reqwest::RequestBuilder, token: Option<&str>) -> reqwest::RequestBuilder {
    match clean(token) {
        Some(t) => req.bearer_auth(t),
        None => req,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built(token: Option<&str>) -> reqwest::Request {
        let client = reqwest::Client::new();
        authorize_with(client.post("http://farga.invalid/signals"), token).build().unwrap()
    }

    #[test]
    fn no_token_adds_no_header() {
        assert!(built(None).headers().get("authorization").is_none());
    }

    #[test]
    fn blank_token_adds_no_header() {
        assert!(built(Some("")).headers().get("authorization").is_none());
        assert!(built(Some("  \n")).headers().get("authorization").is_none());
    }

    #[test]
    fn token_becomes_bearer_header_and_is_sensitive() {
        let req = built(Some("  s3cret \n"));
        let h = req.headers().get("authorization").expect("header present");
        assert_eq!(h.to_str().unwrap(), "Bearer s3cret");
        assert!(h.is_sensitive(), "the header must be redacted from debug output");
        assert!(!format!("{:?}", req).contains("s3cret"));
    }
}
