//! Reading a connection's secret from Vaultix at the moment it is used, and keeping it nowhere.
//! The hub signs in with its machine identity (universal auth), reads the one secret the
//! reference names, and hands it to the call. Each refusal says which part failed (no Vaultix,
//! the sign-in, the access, the secret, the network) and never echoes a secret, the access
//! token or Vaultix's own error text, which may reflect what it was sent.
//!
//! Vaultix's API, as its source declares it (`platform/engine/backend` in the Vaultix
//! repository): `POST /api/v1/auth/universal-auth/login` with `{clientId, clientSecret}`
//! answers `{accessToken, expiresIn, accessTokenMaxTTL, tokenType}`
//! (`routes/v1/identity-universal-auth-router.ts`); `GET /api/v4/secrets/:secretName` with
//! `projectId`, `environment` and `secretPath` answers `{secret: {secretKey, secretValue,
//! secretValueHidden, …}}` (`routes/v4/secret-router.ts`).

use devagotchi_contracts::BridgeError;
use serde::Deserialize;

use super::model::{Reference, SEALED_AS};
use crate::connections::{Connections, refuse};
use crate::ops::settings::store::StoredVaultix;

/// The most of an answer from Vaultix the hub reads.
const MAX_ANSWER: usize = 1024 * 1024;
/// Where the hub's owner sets the Vaultix and its machine identity.
pub const ADMIN_PATH: &str = "/admin#vaultix";

/// Whether `url` is a Vaultix the hub may sign in to: HTTPS, or plain HTTP on this machine's
/// own loopback; an origin only, with no user, query or fragment.
pub fn valid_url(url: &str) -> Result<(), String> {
    let wrong = || {
        format!(
            "{url:?}: Vaultix's address is https://host[:port], or http:// on 127.0.0.1 or localhost, with nothing after it"
        )
    };
    let parsed = reqwest::Url::parse(url).map_err(|_| wrong())?;
    let loopback = matches!(parsed.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
    let scheme = parsed.scheme() == "https" || (parsed.scheme() == "http" && loopback);
    if !scheme
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
        || parsed.path() != "/"
    {
        return Err(wrong());
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SignedIn {
    access_token: String,
}

#[derive(Deserialize)]
struct Found {
    secret: FoundSecret,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FoundSecret {
    secret_value: String,
    #[serde(default)]
    secret_value_hidden: bool,
}

impl Connections {
    /// The Vaultix the hub reads `tenant`'s secrets from: the one set and on in `/admin`, and
    /// only for the hub's own tenant (its home), since the machine identity is the hub's.
    pub async fn vaultix_for(&self, tenant: &str) -> Result<Option<StoredVaultix>, BridgeError> {
        if self.accounts().home_tenant().await? != tenant {
            return Ok(None);
        }
        Ok(self
            .accounts()
            .stored_vaultix()
            .await?
            .filter(|vaultix| vaultix.enabled))
    }

    /// The secret `reference` names, read for `tenant` from Vaultix now and kept nowhere.
    pub async fn vaultix_read(
        &self,
        tenant: &str,
        reference: &Reference,
    ) -> Result<String, BridgeError> {
        if self.accounts().home_tenant().await? != tenant {
            return Err(refuse(
                "vaultix_not_offered",
                "This hub reads Vaultix secrets for its own environment only, never for another account's. Paste the service's key instead.",
            ));
        }
        let vaultix = self
            .accounts()
            .stored_vaultix()
            .await?
            .filter(|vaultix| vaultix.enabled)
            .ok_or_else(|| {
                refuse(
                    "vaultix_not_set",
                    format!("This hub reads from no Vaultix: its owner sets one on {ADMIN_PATH}."),
                )
            })?;
        let secret = self
            .sealer()
            .open_value(SEALED_AS, &vaultix.sealed_secret)
            .ok_or_else(|| {
                refuse(
                    "vaultix_sign_in",
                    format!(
                        "The hub's Vaultix machine identity cannot be opened on this hub: its owner saves it again on {ADMIN_PATH}."
                    ),
                )
            })?;
        let token = self.vaultix_sign_in(&vaultix, &secret).await?;
        self.vaultix_secret(&vaultix.url, &token, reference).await
    }

    /// Signs in to `vaultix` as the hub's machine identity: its access token, held only for
    /// the call that asked.
    pub async fn vaultix_sign_in(
        &self,
        vaultix: &StoredVaultix,
        client_secret: &str,
    ) -> Result<String, BridgeError> {
        let url = format!(
            "{}/api/v1/auth/universal-auth/login",
            vaultix.url.trim_end_matches('/')
        );
        let response = self
            .http()
            .post(url)
            .json(&serde_json::json!({ "clientId": vaultix.client_id, "clientSecret": client_secret }))
            .send()
            .await
            .map_err(|_| unreachable(&vaultix.url, "sign-in"))?;
        let status = response.status().as_u16();
        if status >= 500 {
            return Err(unreachable(&vaultix.url, "sign-in"));
        }
        if !(200..300).contains(&status) {
            return Err(refuse(
                "vaultix_sign_in",
                format!(
                    "Vaultix refused the hub's machine identity (HTTP {status}): check its client id and client secret on {ADMIN_PATH}."
                ),
            ));
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|_| unreachable(&vaultix.url, "sign-in"))?;
        serde_json::from_slice::<SignedIn>(&bytes[..bytes.len().min(MAX_ANSWER)])
            .ok()
            .map(|signed| signed.access_token)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| {
                refuse(
                    "vaultix_sign_in",
                    "Vaultix's answer to the hub's sign-in held no access token.",
                )
            })
    }

    async fn vaultix_secret(
        &self,
        base: &str,
        token: &str,
        reference: &Reference,
    ) -> Result<String, BridgeError> {
        let mut url = reqwest::Url::parse(base).map_err(|_| unreachable(base, "secret"))?;
        url.path_segments_mut()
            .map_err(|_| unreachable(base, "secret"))?
            .pop_if_empty()
            .extend(["api", "v4", "secrets", &reference.name]);
        url.query_pairs_mut()
            .append_pair("projectId", &reference.project)
            .append_pair("environment", &reference.environment)
            .append_pair("secretPath", &reference.path);
        let response = self
            .http()
            .get(url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|_| unreachable(base, "secret"))?;
        let status = response.status().as_u16();
        let missing = || {
            refuse(
                "vaultix_secret_missing",
                format!(
                    "Vaultix has no secret at {reference}: check the reference, or add the secret there."
                ),
            )
        };
        let denied = || {
            refuse(
                "vaultix_denied",
                format!(
                    "The hub's machine identity may not read {reference}: give it read access to that secret in Vaultix."
                ),
            )
        };
        match status {
            200..=299 => {}
            400 | 404 => return Err(missing()),
            401 | 403 => return Err(denied()),
            _ => return Err(unreachable(base, "secret")),
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|_| unreachable(base, "secret"))?;
        let found: Found =
            serde_json::from_slice(&bytes[..bytes.len().min(MAX_ANSWER)]).map_err(|_| missing())?;
        if found.secret.secret_value_hidden {
            return Err(denied());
        }
        if found.secret.secret_value.is_empty() {
            return Err(missing());
        }
        Ok(found.secret.secret_value)
    }
}

fn unreachable(base: &str, step: &str) -> BridgeError {
    refuse(
        "vaultix_unreachable",
        format!(
            "Vaultix at {base} did not answer the hub's {step} request. Try again in a moment."
        ),
    )
}
