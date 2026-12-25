//! Authorization of operations that modify data.

use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, header, request::Parts},
};
use sha2::{Digest, Sha256};
use utoipa::{
    Modify,
    openapi::{
        OpenApi,
        security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    },
};

use super::stops::ApiError;

/// SHA-256 of the administrator API key. The key is a random 256-bit value, so
/// its hash can be public; never commit the key itself.
/// To change it: `printf %s "$KEY" | sha256sum`.
#[rustfmt::skip]
const ADMIN_KEY_SHA256: [u8; 32] = [
    0x25, 0x55, 0xaa, 0x62, 0xf1, 0x01, 0x36, 0xb6,
    0x1d, 0x40, 0x1e, 0x01, 0xa5, 0x0c, 0x77, 0xaa,
    0x55, 0xaa, 0x17, 0x90, 0xd7, 0x19, 0x0f, 0xb2,
    0x4c, 0x50, 0x62, 0xc1, 0x40, 0xc4, 0x28, 0x33,
];

/// Extractor that rejects requests without a valid administrator API key (401).
///
/// Must be the FIRST argument of a handler: extractors run in order, so the
/// request is rejected before its ID or body is even looked at.
pub struct Admin;

impl<S: Sync> FromRequestParts<S> for Admin {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        if is_authorized(&parts.headers, &ADMIN_KEY_SHA256) {
            Ok(Self)
        } else {
            Err(ApiError::unauthorized())
        }
    }
}

/// Checks `Authorization: Bearer <key>`. Comparing hashes instead of the keys
/// means response times reveal nothing useful about the key.
fn is_authorized(headers: &HeaderMap, key_sha256: &[u8; 32]) -> bool {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("Bearer"))
        .is_some_and(|(_, key)| Sha256::digest(key.trim())[..] == key_sha256[..])
}

/// Adds the `AdminApiKey` security scheme to the OpenAPI spec.
pub struct AdminApiKeyScheme;

impl Modify for AdminApiKeyScheme {
    fn modify(&self, openapi: &mut OpenApi) {
        openapi
            .components
            .get_or_insert_default()
            .add_security_scheme(
                "AdminApiKey",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("API Key")
                        .description(Some(
                            "Administrator API key required for operations that modify data.",
                        ))
                        .build(),
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(authorization: Option<&str>) -> bool {
        let mut headers = HeaderMap::new();
        if let Some(value) = authorization {
            headers.insert(header::AUTHORIZATION, value.parse().unwrap());
        }
        is_authorized(&headers, &Sha256::digest("test+key/=").into())
    }

    #[test]
    fn accepts_only_the_valid_bearer_key() {
        assert!(check(Some("Bearer test+key/=")));
        assert!(check(Some("bearer test+key/=")));

        assert!(!check(None));
        assert!(!check(Some("")));
        assert!(!check(Some("Bearer")));
        assert!(!check(Some("Bearer ")));
        assert!(!check(Some("Bearer wrong")));
        assert!(!check(Some("Bearer test+key/=x")));
        assert!(!check(Some("Basic test+key/=")));
        assert!(!check(Some("test+key/=")));
    }
}
