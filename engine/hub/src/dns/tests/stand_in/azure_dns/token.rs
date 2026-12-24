//! The Microsoft identity platform's token endpoint, as the Azure DNS stand-in answers it on its
//! own base: the client credentials grant (RFC 6749 section 4.4) for the tenant, the client and
//! the scope, a wrong secret refused as RFC 6749 section 5.2 and Microsoft's error table say
//! (https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-client-creds-grant-flow,
//! https://learn.microsoft.com/en-us/entra/identity-platform/reference-error-codes, read
//! 2026-12-23), and the token it issues derived from the secret, never holding it.

use std::collections::HashMap;

use axum::{
    Form, Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use sha2::{Digest, Sha256};

use super::super::Shared;
use super::{CLIENT, SCOPE, TENANT};

/// The token issued for `secret`: derived from it, never holding it.
pub(super) fn token_for(secret: &str) -> String {
    let digest = hex::encode(Sha256::digest(
        format!("azure-stand-in:{secret}").as_bytes(),
    ));
    format!("eyJ0eXAiOiJKV1QiLCJhbGciOiJSUzI1NiJ9.{}", &digest[..32])
}

/// The token endpoint's error (RFC 6749 section 5.2), as Microsoft's example shows it.
fn token_error(status: StatusCode, error: &str, code: u64, words: &str) -> Response {
    let trace = "0000aaaa-11bb-cccc-dd22-eeeeee333333";
    let correlation = "aaaa0000-bb11-2222-33cc-444444dddddd";
    let at = "2026-12-23 00:00:00Z";
    (
        status,
        Json(json!({
            "error": error,
            "error_description": format!("AADSTS{code}: {words}\r\nTrace ID: {trace}\r\nCorrelation ID: {correlation}\r\nTimestamp: {at}"),
            "error_codes": [code],
            "timestamp": at,
            "trace_id": trace,
            "correlation_id": correlation,
        })),
    )
        .into_response()
}

pub(super) async fn token(
    State(books): State<Shared>,
    Path(tenant): Path<String>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let field = |name: &str| form.get(name).map(String::as_str).unwrap_or_default();
    let key = books.lock().unwrap().key.clone();
    if tenant != TENANT {
        return token_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            90002,
            "InvalidTenantName - The tenant name wasn't found in the data store.",
        );
    }
    if field("grant_type") != "client_credentials" {
        return token_error(
            StatusCode::BAD_REQUEST,
            "unsupported_grant_type",
            70003,
            "The app requested an unsupported grant type.",
        );
    }
    if field("scope") != SCOPE {
        return token_error(
            StatusCode::BAD_REQUEST,
            "invalid_scope",
            70011,
            "The provided value for the input parameter 'scope' is not valid.",
        );
    }
    if field("client_id") != CLIENT {
        return token_error(
            StatusCode::BAD_REQUEST,
            "unauthorized_client",
            700016,
            "UnauthorizedClient_DoesNotMatchRequest - The application wasn't found in the directory/tenant.",
        );
    }
    if field("client_secret") != key {
        return token_error(
            StatusCode::UNAUTHORIZED,
            "invalid_client",
            7000215,
            "Invalid client secret is provided.",
        );
    }
    Json(json!({ "token_type": "Bearer", "expires_in": 3599, "access_token": token_for(&key) }))
        .into_response()
}
