//! Signing in at a Devagotchi hub (`--hub`): its RFC 8414 metadata, the device login its `/device` page approves, refresh and revoke with the hub's built-in client.

use std::{io::Write, time::Duration};

use base64::Engine;

use super::{
    Account, MAX_WAIT, Refusal, unix_now,
    wire::{DeviceAuthorization, OAuthError, TokenAnswer, read_json},
};

pub(super) const DEVICE_GRANT_HUB: &str = "urn:ietf:params:oauth:grant-type:device_code";

/// The CLI's client id at a hub: built in, no registration (`identity/web/device.rs`).
pub(super) const HUB_CLIENT: &str = "devagotchi-cli";

/// What the CLI asks a hub for: its MCP tools, and a refresh token.
pub(super) const HUB_SCOPE: &str = "mcp offline_access";

pub(super) fn hub_http() -> Result<reqwest::Client, Refusal> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .connect_timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| Refusal::Unavailable(error.to_string()))
}

/// The hub's authorization-server metadata (RFC 8414): where its device authorization,
/// token and revocation endpoints are, whichever auth mode it runs.
pub(super) async fn hub_metadata(
    http: &reqwest::Client,
    hub: &str,
) -> Result<serde_json::Value, Refusal> {
    let response = http
        .get(format!("{hub}/.well-known/oauth-authorization-server"))
        .send()
        .await
        .map_err(|error| Refusal::Unavailable(format!("hub {hub}: {error}")))?;
    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(Refusal::Refused(format!(
            "{hub} has no sign-in of its own (no authorization-server metadata)"
        )));
    }
    if !status.is_success() {
        return Err(Refusal::Unavailable(format!(
            "hub metadata answered {status}"
        )));
    }
    let metadata: serde_json::Value = read_json(response).await?;
    // RFC 8414 §3.3: the metadata is the hub's own only when it names that address.
    let issuer = metadata["issuer"]
        .as_str()
        .unwrap_or("")
        .trim_end_matches('/');
    if issuer != hub {
        return Err(Refusal::Refused(format!(
            "{hub} says its address is {issuer:?}; run `devagotchi login --hub {issuer}`"
        )));
    }
    Ok(metadata)
}

/// Where a hub's parts are, as its `/.well-known/devagotchi.json` names them (every host of
/// the product answers it): the app (`url`), sign-in (`sign_in`'s origin) and the MCP endpoint
/// (`mcp`), each on a host of its own when the product has them (`config/hosts/mod.rs`). A hub
/// that names none of them, or answers no card, has all three at its own address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Addresses {
    pub app: String,
    pub auth: String,
    pub mcp: String,
}

impl Addresses {
    fn at(hub: &str) -> Self {
        Self {
            app: hub.to_string(),
            auth: hub.to_string(),
            mcp: format!("{hub}/mcp"),
        }
    }
}

/// The host of an absolute URL, lowercased, and its scheme.
fn scheme_host(url: &str) -> Option<(&str, String)> {
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split('/').next()?;
    let host = authority
        .rsplit_once(':')
        .map_or(authority, |(host, port)| {
            if port.bytes().all(|b| b.is_ascii_digit()) {
                host
            } else {
                authority
            }
        });
    Some((scheme, host.to_ascii_lowercase()))
}

/// Whether `url` is one of the hub's own addresses: in the hub's scheme, on its host or under
/// the domain its host is under (`app.example.com` takes `auth.example.com`; `example.com`
/// takes `auth.example.com`). A card cannot send the login anywhere else.
pub(super) fn belongs(hub: &str, url: &str) -> bool {
    let (Some((hub_scheme, hub_host)), Some((scheme, host))) = (scheme_host(hub), scheme_host(url))
    else {
        return false;
    };
    if scheme != hub_scheme || host.is_empty() {
        return false;
    }
    if host == hub_host {
        return true;
    }
    if hub_host.parse::<std::net::IpAddr>().is_ok() {
        return false;
    }
    let parent = match hub_host.split_once('.') {
        Some((_, parent)) if parent.contains('.') || parent == "localhost" => parent,
        _ => hub_host.as_str(),
    };
    host.ends_with(&format!(".{parent}")) || host == parent
}

/// The hub's parts (`Addresses`), from its card; its own address for any it does not name or
/// names outside its own domain.
pub(super) async fn hub_addresses(http: &reqwest::Client, hub: &str) -> Addresses {
    let fallback = Addresses::at(hub);
    let card = match http
        .get(format!("{hub}/.well-known/devagotchi.json"))
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => {
            read_json::<serde_json::Value>(response).await.ok()
        }
        _ => None,
    };
    let Some(card) = card else {
        return fallback;
    };
    let named = |field: &str| {
        card[field]
            .as_str()
            .map(|url| url.trim_end_matches('/').to_string())
            .filter(|url| belongs(hub, url))
    };
    let auth = named("sign_in").and_then(|sign_in| {
        sign_in
            .strip_suffix("/auth/login")
            .map(str::to_string)
            .filter(|auth| belongs(hub, auth))
    });
    Addresses {
        app: named("url").unwrap_or(fallback.app),
        auth: auth.unwrap_or(fallback.auth),
        mcp: named("mcp").unwrap_or(fallback.mcp),
    }
}

/// One endpoint the metadata names: on the hub itself, or the hub is not trusted with it.
pub(super) fn hub_endpoint(metadata: &serde_json::Value, hub: &str, name: &str) -> Option<String> {
    metadata[name]
        .as_str()
        .filter(|url| url.starts_with(&format!("{hub}/")))
        .map(str::to_string)
}

/// Sign in at a hub: an account at once where the hub opens them for agents
/// (`auth.mode devagotchi`, claimed later), otherwise device authorization (RFC 8628) at
/// the endpoints the hub's metadata names: the person approves the code on the hub's
/// `/device` page, signed in to their account (`auth.mode hub`).
pub(super) async fn hub_device_login(hub: &str, tell: &mut dyn Write) -> Result<Account, Refusal> {
    let hub = hub.trim_end_matches('/');
    let http = hub_http()?;
    // Sign-in may be on a host of its own (`auth.example.com` beside `app.example.com`).
    let at = hub_addresses(&http, hub).await;
    let agent = http
        .post(format!("{}/auth/agent/start", at.auth))
        .form(&[("client_id", HUB_CLIENT), ("agent", "cli")])
        .send()
        .await
        .map_err(|error| Refusal::Unavailable(format!("hub {hub}: {error}")))?;
    if agent.status().is_success()
        && let Ok(started) = read_json::<serde_json::Value>(agent).await
        && let Some(access) = started["access_token"].as_str()
    {
        let subject = jwt_sub(access)
            .ok_or_else(|| Refusal::Unavailable("hub access token has no subject".into()))?;
        let claim = started["claim_code"].as_str().unwrap_or("");
        let url = started["claim_url"].as_str().unwrap_or("");
        let _ = writeln!(
            tell,
            "Signed in. To keep this account, open {url}\nCode: {claim}"
        );
        return Ok(Account {
            issuer: at.auth.clone(),
            client_id: HUB_CLIENT.into(),
            subject,
            username: None,
            email: None,
            hub: Some(at.app.clone()),
            mcp: Some(at.mcp.clone()),
            access_token: access.to_string(),
            refresh_token: started["refresh_token"].as_str().map(str::to_string),
            expires_at: unix_now() + started["expires_in"].as_u64().unwrap_or(3600),
            signed_in_at: unix_now(),
        });
    }
    let metadata = hub_metadata(&http, &at.auth).await?;
    let (Some(device), Some(token)) = (
        hub_endpoint(&metadata, &at.auth, "device_authorization_endpoint"),
        hub_endpoint(&metadata, &at.auth, "token_endpoint"),
    ) else {
        return Err(Refusal::Refused(format!(
            "{hub} offers no sign-in from a terminal (no device authorization endpoint)"
        )));
    };
    let response = http
        .post(&device)
        .form(&[("client_id", HUB_CLIENT), ("scope", HUB_SCOPE)])
        .send()
        .await
        .map_err(|error| Refusal::Unavailable(format!("hub device authorization: {error}")))?;
    if !response.status().is_success() {
        let status = response.status();
        let error: OAuthError = read_json(response).await.unwrap_or_default();
        return Err(Refusal::Refused(if error.error.is_empty() {
            format!("hub device authorization answered {status}")
        } else {
            error.error
        }));
    }
    let auth: DeviceAuthorization = read_json(response).await?;
    match &auth.verification_uri_complete {
        Some(complete) => {
            let _ = writeln!(
                tell,
                "To sign in, open {complete}\n  and check it shows the code {} (or open {} and enter it)",
                auth.user_code, auth.verification_uri
            );
        }
        None => {
            let _ = writeln!(
                tell,
                "To sign in, open {} and enter the code {}",
                auth.verification_uri, auth.user_code
            );
        }
    }
    let _ = writeln!(tell, "Waiting for you to approve it there…");
    let started = unix_now();
    let mut interval = Duration::from_secs(auth.interval.unwrap_or(5).max(1));
    let deadline = Duration::from_secs(auth.expires_in).min(MAX_WAIT);
    loop {
        tokio::time::sleep(interval).await;
        if Duration::from_secs(unix_now().saturating_sub(started)) > deadline {
            return Err(Refusal::Refused(
                "the code expired before it was approved; run `devagotchi login` again".into(),
            ));
        }
        let response = http
            .post(&token)
            .form(&[
                ("grant_type", DEVICE_GRANT_HUB),
                ("device_code", auth.device_code.as_str()),
                ("client_id", HUB_CLIENT),
            ])
            .send()
            .await
            .map_err(|error| Refusal::Unavailable(format!("hub token: {error}")))?;
        let status = response.status();
        if status.is_success() {
            let tokens: TokenAnswer = read_json(response).await?;
            return hub_account(&http, &at, tokens).await;
        }
        let error: OAuthError = read_json(response).await.unwrap_or_default();
        match error.error.as_str() {
            "authorization_pending" => {}
            "slow_down" => interval += Duration::from_secs(5),
            "access_denied" => {
                return Err(Refusal::Refused("you cancelled the sign-in".into()));
            }
            "expired_token" => {
                return Err(Refusal::Refused(
                    "the code expired before it was approved; run `devagotchi login` again".into(),
                ));
            }
            "" => return Err(Refusal::Unavailable(format!("hub token answered {status}"))),
            other => return Err(Refusal::Refused(other.to_string())),
        }
    }
}

/// The account a hub's tokens speak for: a signed token names it (`auth.mode devagotchi`);
/// an opaque one (`auth.mode hub`) is asked about at the app's `/api/v1/me`.
pub(super) async fn hub_account(
    http: &reqwest::Client,
    at: &Addresses,
    tokens: TokenAnswer,
) -> Result<Account, Refusal> {
    let hub = at.app.as_str();
    let now = unix_now();
    let (subject, username) = match jwt_sub(&tokens.access_token) {
        Some(subject) => (subject, None),
        None => {
            let response = http
                .get(format!("{hub}/api/v1/me"))
                .bearer_auth(&tokens.access_token)
                .send()
                .await
                .map_err(|error| Refusal::Unavailable(format!("hub /api/v1/me: {error}")))?;
            if !response.status().is_success() {
                return Err(Refusal::Unavailable(format!(
                    "hub /api/v1/me answered {}",
                    response.status()
                )));
            }
            let me: serde_json::Value = read_json(response).await?;
            let subject = me["subject"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| Refusal::Unavailable("the hub named no account".into()))?;
            (
                subject.to_string(),
                me["name"]
                    .as_str()
                    .filter(|n| !n.is_empty())
                    .map(str::to_string),
            )
        }
    };
    Ok(Account {
        issuer: at.auth.clone(),
        client_id: HUB_CLIENT.into(),
        subject,
        username,
        email: None,
        hub: Some(at.app.clone()),
        mcp: Some(at.mcp.clone()),
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        expires_at: now + tokens.expires_in.unwrap_or(3600),
        signed_in_at: now,
    })
}

/// A hub's token endpoint from its metadata; `/token` (`auth.mode devagotchi`) when the
/// metadata cannot be read.
pub(super) async fn hub_token_endpoint(http: &reqwest::Client, hub: &str) -> String {
    match hub_metadata(http, hub).await {
        Ok(metadata) => hub_endpoint(&metadata, hub, "token_endpoint"),
        Err(_) => None,
    }
    .unwrap_or_else(|| format!("{hub}/token"))
}

pub(super) async fn hub_refresh(account: &Account) -> Result<Account, Refusal> {
    let Some(refresh) = account.refresh_token.as_deref() else {
        return Err(Refusal::Refused("no refresh token".into()));
    };
    let hub = account.issuer.trim_end_matches('/');
    let http = hub_http()?;
    let token = hub_token_endpoint(&http, hub).await;
    let body: serde_json::Value = http
        .post(token)
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh),
            ("client_id", HUB_CLIENT),
        ])
        .send()
        .await
        .map_err(|error| Refusal::Unavailable(error.to_string()))?
        .error_for_status()
        .map_err(|error| Refusal::Unavailable(error.to_string()))?
        .json()
        .await
        .map_err(|_| Refusal::Unavailable("hub refresh was not JSON".into()))?;
    let access = body["access_token"]
        .as_str()
        .ok_or_else(|| Refusal::Unavailable("hub sent no access token".into()))?
        .to_string();
    Ok(Account {
        issuer: account.issuer.clone(),
        client_id: account.client_id.clone(),
        subject: jwt_sub(&access).unwrap_or_else(|| account.subject.clone()),
        username: account.username.clone(),
        email: account.email.clone(),
        hub: account.hub.clone(),
        mcp: account.mcp.clone(),
        access_token: access,
        refresh_token: body["refresh_token"]
            .as_str()
            .map(str::to_string)
            .or_else(|| account.refresh_token.clone()),
        expires_at: unix_now() + body["expires_in"].as_u64().unwrap_or(3600),
        signed_in_at: account.signed_in_at,
    })
}

/// End a hub account's tokens (RFC 7009) at the revocation endpoint its hub names: the
/// refresh token first, which ends the whole family on a hub with its own accounts.
pub(super) async fn hub_revoke(account: &Account) -> Result<(), Refusal> {
    let hub = account.issuer.trim_end_matches('/');
    let http = hub_http()?;
    let metadata = hub_metadata(&http, hub).await?;
    let Some(revoke) = hub_endpoint(&metadata, hub, "revocation_endpoint") else {
        return Err(Refusal::Refused(
            "the hub names no revocation endpoint".into(),
        ));
    };
    for token in [
        account.refresh_token.as_deref(),
        Some(account.access_token.as_str()),
    ]
    .into_iter()
    .flatten()
    {
        let response = http
            .post(&revoke)
            .form(&[("token", token), ("client_id", HUB_CLIENT)])
            .send()
            .await
            .map_err(|error| Refusal::Unavailable(format!("hub revoke: {error}")))?;
        if !response.status().is_success() {
            return Err(Refusal::Unavailable(format!(
                "hub revoke answered {}",
                response.status()
            )));
        }
    }
    Ok(())
}

pub(super) fn jwt_sub(token: &str) -> Option<String> {
    let payload = token.split('.').nth(1)?;
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload.trim_end_matches('='))
        .ok()?;
    serde_json::from_slice::<serde_json::Value>(&bytes)
        .ok()?
        .get("sub")?
        .as_str()
        .map(str::to_string)
}
