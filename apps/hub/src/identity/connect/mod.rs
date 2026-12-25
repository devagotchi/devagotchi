//! `devagotchi hub connect-nomen`: the hub joins a Nomen with the approval of someone who
//! manages its project.
//!
//! They approve a device code (on any device; a phone will do) through the `devagotchi-cli`
//! app that Nomen's deploy made in the "Devagotchi" project. With that approval, and nothing
//! else, this command adds the hub's own apps to the same project: an API app whose key Nomen
//! generates and hands back to this process only (it is written here, owner-only, and never
//! travels anywhere else), and a browser app for the hub's sign-in page. No secret is typed,
//! pasted or copied between machines.
//!
//! The hub keeps its own accounts (`auth.mode hub`, with `/admin`, passkeys and passwords):
//! Nomen becomes one more way in, the sign-in `nomen` (Continue with Shippin) for the browser
//! app and `auth.nomen` for Nomen's tokens at `/mcp`. It makes nobody the owner: who owns the
//! hub stays its accounts' (the claim, or `devagotchi hub owner`), and a Nomen sign-in reaches
//! an account once that account's person adds it. An earlier run's `auth.mode nomen` and its
//! `web` section become this.
//!
//! Running it again against the same project reuses the apps, adds a fresh key, and keeps
//! the clients already listed.

use std::{
    io::Write,
    path::{Path, PathBuf},
};

use base64::Engine;
use devagotchi_contracts::{BridgeError, BridgeResult};
use serde_json::{Value, json};

use crate::{engine::config::HubConfig, identity::login::Issuer};

/// Nomen's management API, on top of the sign-in itself.
pub const API_SCOPE: &str =
    "openid profile email offline_access urn:nomen:iam:org:project:id:nomen:aud";
pub const API_APP: &str = "devagotchi-hub";
pub const WEB_APP: &str = "devagotchi-hub-web";
/// The public PKCE app hosted AI clients sign people in through (a claude.ai or claude.com
/// custom connector takes its client id); no secret, so nothing to hand over.
pub const AI_APP: &str = "devagotchi-ai-connectors";
pub const AI_REDIRECTS: [&str; 2] = [
    "https://claude.ai/api/mcp/auth_callback",
    "https://claude.com/api/mcp/auth_callback",
];
pub const KEY_FILE: &str = "nomen-key.json";
/// The sign-in it adds: the guided card's name (`identity/web/sign_in_cards.rs`), which the
/// site labels.
pub const SIGN_IN: &str = "nomen";

#[derive(Debug, PartialEq, Eq)]
pub struct Connect {
    pub state: PathBuf,
    pub config: PathBuf,
    pub issuer: String,
    pub client_id: String,
    pub project: String,
}

fn err(code: &str, message: impl Into<String>) -> BridgeError {
    BridgeError::new(code, message.into())
}

pub async fn run(connect: &Connect, tell: &mut dyn Write) -> BridgeResult<()> {
    let text = std::fs::read_to_string(&connect.config)
        .map_err(|e| err("config", format!("{}: {e}", connect.config.display())))?;
    let mut doc: Value = serde_json::from_str(&text).map_err(|e| {
        err(
            "invalid_config",
            format!("{}: {e}", connect.config.display()),
        )
    })?;
    let public_url = doc["public_url"]
        .as_str()
        .filter(|u| u.starts_with("https://") || u.starts_with("http://127.0.0.1"))
        .ok_or_else(|| err("invalid_config", "public_url must be the hub's https URL"))?
        .trim_end_matches('/')
        .to_string();
    if !valid_id(&connect.project) || !valid_id(&connect.client_id) {
        return Err(err(
            "invalid_cli",
            "--project and --client-id are the numeric ids Nomen's deploy printed",
        ));
    }
    let earlier = earlier(&doc).clone();
    let same_project = earlier["audiences"]
        .as_array()
        .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(&connect.project)));

    let issuer =
        Issuer::new(&connect.issuer, &connect.client_id).map_err(|e| err("invalid_cli", e))?;
    let _ = writeln!(
        tell,
        "Approve joining this hub to Nomen project {}, in Nomen at {}.",
        connect.project, connect.issuer
    );
    let approver = issuer
        .login_with_scope(API_SCOPE, tell)
        .await
        .map_err(|e| err("nomen", e.to_string()))?;
    let _ = writeln!(
        tell,
        "Approved by {} ({}).",
        approver.display_name(),
        approver.subject
    );

    let nomen = Management::new(&connect.issuer, approver.access_token())?;
    let project = connect.project.as_str();
    let api = match nomen.find_app(project, API_APP).await? {
        Some(app) => app,
        None => {
            let created = nomen
                .post(
                    &format!("/management/v1/projects/{project}/apps/api"),
                    &json!({ "name": API_APP, "authMethodType": "API_AUTH_METHOD_TYPE_PRIVATE_KEY_JWT" }),
                )
                .await?;
            App::created(&created)?
        }
    };
    let key = nomen
        .post(
            &format!("/management/v1/projects/{project}/apps/{}/keys", api.id),
            &json!({ "type": "KEY_TYPE_JSON" }),
        )
        .await?;
    let key = base64::engine::general_purpose::STANDARD
        .decode(key["keyDetails"].as_str().unwrap_or(""))
        .map_err(|_| err("nomen", "Nomen's key is not base64"))?;
    let parsed: Value =
        serde_json::from_slice(&key).map_err(|_| err("nomen", "Nomen's key is not JSON"))?;
    if parsed["clientId"].as_str() != Some(api.client_id.as_str()) {
        return Err(err("nomen", "Nomen's key is for another app"));
    }

    // Where the hub's own sign-in page sends a Nomen sign-in back (`identity/web/providers.rs`).
    let callback = format!("{public_url}/auth/provider/{SIGN_IN}/callback");
    let web = match nomen.find_app(project, WEB_APP).await? {
        Some(app) if app.redirects.contains(&callback) => app,
        Some(_) => {
            return Err(err(
                "nomen",
                format!(
                    "{WEB_APP} exists in project {project} without the redirect {callback}; add it in the console or delete the app"
                ),
            ));
        }
        None => {
            let created = nomen
                .post(
                    &format!("/management/v1/projects/{project}/apps/oidc"),
                    &json!({
                        "name": WEB_APP,
                        "appType": "OIDC_APP_TYPE_USER_AGENT",
                        "authMethodType": "OIDC_AUTH_METHOD_TYPE_NONE",
                        "responseTypes": ["OIDC_RESPONSE_TYPE_CODE"],
                        "grantTypes": ["OIDC_GRANT_TYPE_AUTHORIZATION_CODE", "OIDC_GRANT_TYPE_REFRESH_TOKEN"],
                        "redirectUris": [callback],
                        "accessTokenType": "OIDC_TOKEN_TYPE_BEARER",
                    }),
                )
                .await?;
            App::created(&created)?
        }
    };

    let ai = match nomen.find_app(project, AI_APP).await? {
        Some(app) => app,
        None => {
            let created = nomen
                .post(
                    &format!("/management/v1/projects/{project}/apps/oidc"),
                    &json!({
                        "name": AI_APP,
                        "appType": "OIDC_APP_TYPE_NATIVE",
                        "authMethodType": "OIDC_AUTH_METHOD_TYPE_NONE",
                        "responseTypes": ["OIDC_RESPONSE_TYPE_CODE"],
                        "grantTypes": ["OIDC_GRANT_TYPE_AUTHORIZATION_CODE", "OIDC_GRANT_TYPE_REFRESH_TOKEN"],
                        "redirectUris": AI_REDIRECTS,
                        "accessTokenType": "OIDC_TOKEN_TYPE_BEARER",
                    }),
                )
                .await?;
            App::created(&created)?
        }
    };

    let key_path = connect.state.join(KEY_FILE);
    write_private(&key_path, &key)?;
    let mut clients: Vec<String> = if same_project {
        earlier["clients"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    for client in [&connect.client_id, &web.client_id, &ai.client_id] {
        if !clients.contains(client) {
            clients.push(client.clone());
        }
    }
    let issuer = connect.issuer.trim_end_matches('/');
    // The hub's own accounts stay (any other `auth` the config had is replaced by them), with
    // Nomen beside them: its tokens at `/mcp`, and its sign-in on the hub's own page.
    let mut auth = match doc["auth"].take() {
        Value::Object(auth) if auth.get("mode") == Some(&json!("hub")) => auth,
        _ => serde_json::Map::from_iter([("mode".to_string(), json!("hub"))]),
    };
    auth.insert(
        "nomen".into(),
        json!({ "issuer": issuer, "audiences": [project], "clients": clients, "key_file": key_path }),
    );
    let mut providers = auth
        .get("providers")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    providers.retain(|provider| provider["name"] != SIGN_IN);
    providers.push(
        json!({ "kind": "oidc", "name": SIGN_IN, "issuer": issuer, "client_id": web.client_id }),
    );
    auth.insert("providers".into(), Value::Array(providers));
    doc["auth"] = Value::Object(auth);
    // Nomen's own browser login is for a hub without accounts: this one signs in itself.
    if let Some(top) = doc.as_object_mut() {
        top.remove("web");
    }
    let new_text = serde_json::to_string_pretty(&doc).map_err(|e| err("config", e.to_string()))?;
    // Checked as `serve` reads it: with this environment's variables for the secrets it names.
    HubConfig::parse_with(&new_text, |name| std::env::var(name).ok())?;

    let backup = connect.config.with_extension(format!(
        "json.before-connect-nomen-{}",
        crate::identity::login::unix_now()
    ));
    write_private(&backup, text.as_bytes())?;
    write_private(&connect.config, format!("{new_text}\n").as_bytes())?;
    let stale = doc["grants"].as_array().map_or(0, Vec::len);
    let _ = writeln!(
        tell,
        "Connected: project {project}, API app {} (key in {}), web app {} (the sign-in {SIGN_IN} on {public_url}/auth/login).\nThe hub keeps its own accounts and its owner: a Nomen sign-in reaches an account once its person adds it from their account page.\nFor a claude.ai or claude.com connector to {public_url}/mcp, use the OAuth client id {} (no secret).\nThe previous config is in {}.\n{stale} grant(s) name subjects from before; people and agents sign in again and get new ones.\nRestart the hub to use it: systemctl --user restart devagotchi-hub",
        api.client_id,
        key_path.display(),
        web.client_id,
        ai.client_id,
        backup.display()
    );
    Ok(())
}

/// What an earlier run wrote for Nomen: `auth.nomen` of a hub with its own accounts, or the
/// whole `auth` of a hub an older run put in `auth.mode nomen`.
fn earlier(doc: &Value) -> &Value {
    match doc["auth"]["mode"].as_str() {
        Some("hub") => &doc["auth"]["nomen"],
        Some("nomen") => &doc["auth"],
        _ => &Value::Null,
    }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 32 && id.bytes().all(|b| b.is_ascii_digit())
}

/// Write `bytes` to `path` readable by the owner only, replacing it whole: a temporary
/// file in the same directory, made 0600 before anything is written, then renamed.
fn write_private(path: &Path, bytes: &[u8]) -> BridgeResult<()> {
    let dir = path.parent().ok_or_else(|| err("config", "no directory"))?;
    std::fs::create_dir_all(dir).map_err(|e| err("config", e.to_string()))?;
    let tmp = dir.join(format!(
        ".{}.tmp-{}",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("file"),
        std::process::id()
    ));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&tmp)
        .map_err(|e| err("config", format!("{}: {e}", tmp.display())))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| err("config", e.to_string()))?;
    std::fs::rename(&tmp, path).map_err(|e| err("config", format!("{}: {e}", path.display())))
}

/// One app in a Nomen project, as the hub needs it.
struct App {
    id: String,
    client_id: String,
    redirects: Vec<String>,
}

impl App {
    fn created(answer: &Value) -> BridgeResult<Self> {
        Ok(Self {
            id: field(answer, "appId")?,
            client_id: field(answer, "clientId")?,
            redirects: Vec::new(),
        })
    }
}

fn field(value: &Value, name: &str) -> BridgeResult<String> {
    value[name]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(String::from)
        .ok_or_else(|| err("nomen", format!("Nomen's answer has no {name}")))
}

/// Nomen's management API as the owner who approved.
struct Management {
    base: String,
    token: String,
    http: reqwest::Client,
}

impl Management {
    fn new(issuer: &str, token: &str) -> BridgeResult<Self> {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| err("nomen", e.to_string()))?;
        Ok(Self {
            base: issuer.trim_end_matches('/').to_string(),
            token: token.to_string(),
            http,
        })
    }

    async fn post(&self, path: &str, body: &Value) -> BridgeResult<Value> {
        let response = self
            .http
            .post(format!("{}{path}", self.base))
            .bearer_auth(&self.token)
            .json(body)
            .send()
            .await
            .map_err(|e| err("nomen", format!("Nomen {path}: {e}")))?;
        let status = response.status();
        let bytes = response
            .bytes()
            .await
            .map_err(|e| err("nomen", format!("Nomen {path}: {e}")))?;
        if !status.is_success() {
            let why: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
            let message = why["message"].as_str().unwrap_or("");
            return Err(err(
                if status.as_u16() == 403 {
                    "not_owner"
                } else {
                    "nomen"
                },
                format!("Nomen {path} answered {status} {message}"),
            ));
        }
        serde_json::from_slice(&bytes).map_err(|_| err("nomen", format!("Nomen {path}: not JSON")))
    }

    async fn find_app(&self, project: &str, name: &str) -> BridgeResult<Option<App>> {
        let found = self
            .post(
                &format!("/management/v1/projects/{project}/apps/_search"),
                &json!({ "queries": [{ "nameQuery": { "name": name, "method": "TEXT_QUERY_METHOD_EQUALS" } }] }),
            )
            .await?;
        let Some(app) = found["result"].as_array().and_then(|r| r.first()) else {
            return Ok(None);
        };
        let config = if app["apiConfig"].is_object() {
            &app["apiConfig"]
        } else {
            &app["oidcConfig"]
        };
        Ok(Some(App {
            id: field(app, "id")?,
            client_id: field(config, "clientId")?,
            redirects: config["redirectUris"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default(),
        }))
    }
}

#[cfg(test)]
mod tests;
