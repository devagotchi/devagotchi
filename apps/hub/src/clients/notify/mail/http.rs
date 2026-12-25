//! Mail's typed endpoints (`.ai/engine/patterns/api.md`), for Cloud Admin › Settings › Email, listed
//! with notify's (`super::super::http::ENDPOINTS`):
//!
//! - [`NOTIFY_MAIL_GET`]: the way mail goes now, the address it is sent as, the email catalog,
//!   and the last sends (`service:read`).
//! - [`NOTIFY_MAIL_SAVE`]: send through this provider or custom server as this address: its
//!   credentials proven first (an SMTP server's TLS and login, an API's check), then kept sealed,
//!   put in use, and in force at once; an account of the same provider it replaces is forgotten
//!   (`settings:manage`). A secret left empty keeps the one in use, for the same provider.
//! - [`NOTIFY_MAIL_TEST`]: one test message to an address typed there (`settings:manage`).
//! - `notify_mail_records_get` and `notify_mail_records_set`: the sending domain's records
//!   (`super::records::http`).
//!
//! Who asks comes from the browser's session (G8): the hub's owner, or staff whose roles hold the
//! permission. Anyone else gets the empty `not_found`. A change also carries this hub's origin,
//! and is on the audit log; no secret is in any answer, refusal or audit line.

use std::collections::{BTreeMap, HashMap};

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use devagotchi_contracts::{Ai, BridgeError, Endpoint, HttpMethod};
use devagotchi_providers::{Kind, ProviderEntry};
use serde_json::json;

use super::model::{
    EMAIL_PATH, Failure, MailAnswer, MailSave, MailSaved, MailSendRow, MailTest, MailTested,
    Purpose, Sender, masked,
};
use crate::AppState;
use crate::identity::Subject;
use crate::identity::authz::http::{can, from_here, on_staff};
use crate::identity::authz::model::Permission;
use crate::ops::audit::AuditEntry;
use crate::ops::providers::model::ProviderConnect;
use crate::ui::web::routes::Who;

pub(super) const OPERATOR: Ai = Ai::PersonOnly(
    "the operator chooses how the service sends mail and types its secrets on Cloud Admin's own page",
);

pub(super) const READ: &[&str] = &[
    "not_found",
    "not_from_this_hub",
    "sign_in_required",
    "not_permitted",
    "issuer_unavailable",
];

/// `notify_mail_get`: what Settings › Email shows.
pub const NOTIFY_MAIL_GET: Endpoint = Endpoint {
    name: "notify_mail_get",
    method: HttpMethod::Get,
    path: "/api/v1/notify/mail",
    input: None,
    output: "MailAnswer",
    refusals: READ,
    ai: OPERATOR,
    gate: None,
};

/// `notify_mail_save`: send through this provider as this address.
pub const NOTIFY_MAIL_SAVE: Endpoint = Endpoint {
    name: "notify_mail_save",
    method: HttpMethod::Post,
    path: "/api/v1/notify/mail",
    input: Some("MailSave"),
    output: "MailSaved",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "issuer_unavailable",
        "invalid_request",
        "unknown_provider",
        "invalid_sender",
        "invalid_credentials",
        "credentials_refused",
        "check_failed",
        "mail_refused",
    ],
    ai: OPERATOR,
    gate: None,
};

/// `notify_mail_test`: one test message, through the way in use.
pub const NOTIFY_MAIL_TEST: Endpoint = Endpoint {
    name: "notify_mail_test",
    method: HttpMethod::Post,
    path: "/api/v1/notify/mail/test",
    input: Some("MailTest"),
    output: "MailTested",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "issuer_unavailable",
        "invalid_request",
        "mail_not_set_up",
    ],
    ai: OPERATOR,
    gate: None,
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route(NOTIFY_MAIL_GET.path, get(mail_get).post(mail_save))
        .route(NOTIFY_MAIL_TEST.path, post(mail_test))
        .merge(super::records::http::routes())
}

/// A refusal as the UI's `call` reads it: `{error: {code, message, next}}`.
pub(super) fn refuse(status: StatusCode, code: &str, message: &str, next: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "error": { "code": code, "message": message, "next": next } })),
    )
        .into_response()
}

pub(super) fn refused(status: StatusCode, code: &str, message: &str) -> Response {
    refuse(status, code, message, EMAIL_PATH)
}

pub(super) fn answer_with(body: impl serde::Serialize) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

pub(super) fn not_found() -> Response {
    refuse(StatusCode::NOT_FOUND, "not_found", "Nothing here.", "/")
}

pub(super) fn unavailable(error: &BridgeError) -> Response {
    tracing::error!(target: "hub", "mail: {}", error.message);
    refused(
        StatusCode::SERVICE_UNAVAILABLE,
        "issuer_unavailable",
        "The hub could not answer just now; nothing was changed. Try again in a minute.",
    )
}

/// The person behind a request to Settings › Email, holding `needs`: the hub's owner, or staff
/// whose roles include it. A change must carry this hub's origin; a read must come from its pages.
pub(super) async fn person(
    state: &AppState,
    headers: &HeaderMap,
    needs: Permission,
    change: bool,
) -> Result<Subject, Response> {
    let here = if change {
        crate::ui::web::from_this_hub(headers, &state.hub.config)
    } else {
        from_here(state, headers)
    };
    if !here {
        return Err(refused(
            StatusCode::FORBIDDEN,
            "not_from_this_hub",
            "Open Cloud Admin › Settings › Email on this hub itself; nothing was changed.",
        ));
    }
    if state.passkeys.is_none() || state.hub.providers.is_none() {
        return Err(not_found());
    }
    let subject = match crate::commercial::tenancy::web::roles::runner(state, headers).await {
        Who::Person(subject) => subject,
        Who::SignedOut => {
            return Err(refuse(
                StatusCode::UNAUTHORIZED,
                "sign_in_required",
                "Sign in as someone who runs this hub to see its email.",
                &format!(
                    "/auth/login?return_to={}",
                    crate::ui::web::encode(EMAIL_PATH)
                ),
            ));
        }
        Who::Unavailable => {
            return Err(refused(
                StatusCode::SERVICE_UNAVAILABLE,
                "issuer_unavailable",
                "The hub could not check your sign-in just now. Nothing was changed; try again in a minute.",
            ));
        }
        Who::NotSetUp => return Err(not_found()),
    };
    if !state.hub.config.is_owner(&subject.id) && !on_staff(state, &subject.id) {
        return Err(not_found());
    }
    if !can(state, &subject.id, needs) {
        return Err(refused(
            StatusCode::FORBIDDEN,
            "not_permitted",
            &format!(
                "Your role does not include {}, so nothing was changed. Ask the hub's operator for a role that does.",
                needs.as_str()
            ),
        ));
    }
    Ok(subject)
}

/// The audit line of a change, by `subject`; never what was typed.
pub(super) async fn audited(state: &AppState, subject: &str, tool: &str) -> Result<(), Response> {
    state
        .hub
        .audit
        .record(&AuditEntry {
            subject,
            via: "console",
            tool,
            broker: "",
            operation_id: "",
            outcome: "ok",
        })
        .await
        .map(|_| ())
        .map_err(|error| unavailable(&error))
}

/// Settings › Email as it stands, for `subject`.
async fn answer(state: &AppState, subject: &str) -> Result<MailAnswer, BridgeError> {
    let mail = state
        .passkeys
        .as_ref()
        .map(|hub| hub.mail().clone())
        .ok_or_else(|| BridgeError::new("not_found", "no mail here"))?;
    let (sends, sent_today, failed_today) = mail.log().await?;
    let providers: Vec<ProviderEntry> = devagotchi_providers::of_kind(Kind::Email)
        .filter(|provider| super::service::supports(provider))
        .map(devagotchi_providers::Provider::entry)
        .collect();
    Ok(MailAnswer {
        can_change: can(state, subject, Permission::SettingsManage),
        in_use: mail.in_use(),
        from: mail
            .sender()
            .map(|sender| sender.header())
            .unwrap_or_default(),
        providers,
        sends,
        sent_today,
        failed_today,
    })
}

async fn mail_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let subject = match person(&state, &headers, Permission::ServiceRead, false).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    match answer(&state, &subject.id).await {
        Ok(answer) => answer_with(answer),
        Err(error) => unavailable(&error),
    }
}

/// [`NOTIFY_MAIL_SAVE`].
async fn mail_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<MailSave>, JsonRejection>,
) -> Response {
    let subject = match person(&state, &headers, Permission::SettingsManage, true).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => {
            return refused(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &format!("Not a MailSave: {}", rejection.body_text()),
            );
        }
    };
    let (Some(hub), Some(providers)) = (state.passkeys.clone(), state.hub.providers.clone()) else {
        return not_found();
    };
    let Some(provider) = devagotchi_providers::find(Kind::Email, input.provider.trim())
        .filter(|provider| super::service::supports(provider))
    else {
        return refused(
            StatusCode::BAD_REQUEST,
            "unknown_provider",
            "Pick a provider from the list, or custom SMTP.",
        );
    };
    let sender = match Sender::parse(&input.from) {
        Ok(sender) => sender,
        Err(why) => return refused(StatusCode::BAD_REQUEST, "invalid_sender", &why),
    };
    // A secret left empty keeps the one the account in use holds, for the same provider.
    let in_use = match providers.in_use(Kind::Email).await {
        Ok(in_use) => in_use,
        Err(error) => return unavailable(&error),
    };
    let mut credentials: BTreeMap<String, String> = input
        .credentials
        .iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(id, value)| (id.clone(), value.trim().to_string()))
        .collect();
    let replacing = in_use
        .as_ref()
        .filter(|in_use| in_use.provider.id == provider.id);
    if let Some(in_use) = replacing {
        for credential in provider.credentials.iter().filter(|c| c.secret) {
            if !credentials.contains_key(&credential.id)
                && let Some(kept) = in_use.credentials.get(&credential.id)
            {
                credentials.insert(credential.id.clone(), kept.clone());
            }
        }
    }
    // An SMTP server is proven here, before anything is kept: TLS and the login, nothing sent.
    if matches!(provider.connect, devagotchi_providers::Connect::Smtp { .. }) {
        let checked = match super::service::open(provider, &credentials, None) {
            Ok(adapter) => adapter.check(&sender).await,
            Err(why) => Err(why),
        };
        if let Err(why) = checked {
            let code = if why.failure == Failure::Invalid {
                "invalid_credentials"
            } else {
                "mail_refused"
            };
            return refused(
                StatusCode::BAD_REQUEST,
                code,
                &format!("{} Nothing was kept.", why.message),
            );
        }
    }
    // Its name here: the provider's, numbered past one an account of the same provider holds.
    let taken = providers.list().await.unwrap_or_default();
    let label = (1..)
        .map(|n| match n {
            1 => provider.name.clone(),
            n => format!("{} {n}", provider.name),
        })
        .find(|label| {
            !taken
                .iter()
                .any(|a| a.kind == Kind::Email && &a.label == label)
        })
        .unwrap_or_default();
    let connect = ProviderConnect {
        kind: Kind::Email,
        provider: provider.id.clone(),
        label: Some(label),
        credentials: credentials.clone(),
    };
    let (account, check) = match providers.connect(&subject.id, &connect).await {
        Ok(connected) => connected,
        Err(error) => {
            let status = match error.code.as_str() {
                "credentials_refused" | "check_failed" => StatusCode::BAD_GATEWAY,
                "invalid_credentials" | "unknown_provider" => StatusCode::BAD_REQUEST,
                _ => return unavailable(&error),
            };
            return refuse(status, &error.code, &error.message, EMAIL_PATH);
        }
    };
    if let Err(error) = providers.put_in_use(&account.id).await {
        return unavailable(&error);
    }
    // The accounts of the same provider this one replaces are forgotten.
    if let Ok(all) = providers.list().await {
        for old in all.iter().filter(|old| {
            old.kind == Kind::Email && old.provider == provider.id && old.id != account.id
        }) {
            if let Err(error) = providers.disconnect(&old.id).await {
                tracing::error!(target: "hub", "mail: forgetting {}: {}", old.label, error.message);
            }
        }
    }
    // The group's whole form, as its card sends it: the sender changed, the rest as it is.
    let values = HashMap::from([
        ("mail.from".to_string(), sender.header()),
        (
            "mail.per_address_per_hour".to_string(),
            state.hub.config.live().mail_per_address.to_string(),
        ),
    ]);
    if let Err(why) = crate::ops::settings::service::save_group(
        &state,
        &subject.id,
        crate::engine::config::live::Group::Email,
        &values,
    )
    .await
    {
        let why = match why {
            crate::ops::settings::service::SaveRefused::Invalid(reasons) => reasons.join(" "),
            crate::ops::settings::service::SaveRefused::Store => "the store did not answer".into(),
        };
        tracing::error!(target: "hub", "mail: the sender was not saved: {why}");
        return refused(
            StatusCode::SERVICE_UNAVAILABLE,
            "issuer_unavailable",
            "The provider is connected, but the address mail is sent as was not saved: save again.",
        );
    }
    if let Err(error) = hub.mail().apply(Some(&providers)).await {
        return unavailable(&error);
    }
    if let Err(refusal) = audited(&state, &subject.id, NOTIFY_MAIL_SAVE.audit_name()).await {
        return refusal;
    }
    // Its line in the log (POA&M 194): the provider mail goes through now, never what was typed.
    let (actor, provider) = (subject.id.as_str(), provider.id.as_str());
    tracing::info!(target: "hub", kind = "mail.chosen", actor, provider, "act");
    match answer(&state, &subject.id).await {
        Ok(answer) => answer_with(MailSaved {
            message: check.message,
            answer,
        }),
        Err(error) => unavailable(&error),
    }
}

/// [`NOTIFY_MAIL_TEST`].
async fn mail_test(
    State(state): State<AppState>,
    headers: HeaderMap,
    input: Result<Json<MailTest>, JsonRejection>,
) -> Response {
    let subject = match person(&state, &headers, Permission::SettingsManage, true).await {
        Ok(subject) => subject,
        Err(refusal) => return refusal,
    };
    let Json(input) = match input {
        Ok(input) => input,
        Err(rejection) => {
            return refused(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                &format!("Not a MailTest: {}", rejection.body_text()),
            );
        }
    };
    let Some(hub) = state.passkeys.clone() else {
        return not_found();
    };
    let mail = hub.mail().clone();
    if !mail.available() {
        return refused(
            StatusCode::CONFLICT,
            "mail_not_set_up",
            "This hub sends no mail yet: choose a provider above first.",
        );
    }
    let Some(to) = super::model::address_of(&input.to) else {
        return refused(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Send the test to one email address.",
        );
    };
    let public_url = state.hub.config.public_url.clone();
    let (subject_line, body) = super::service::test_letter(
        &hub.site().name(),
        &public_url,
        "Cloud Admin › Settings › Email",
    );
    let sent = mail.send(Purpose::Test, &to, &subject_line, &body).await;
    if let Err(refusal) = audited(&state, &subject.id, NOTIFY_MAIL_TEST.audit_name()).await {
        return refusal;
    }
    let provider = mail
        .in_use()
        .map(|in_use| in_use.provider_name)
        .unwrap_or_default();
    let send = MailSendRow {
        at: crate::engine::system::now_secs(),
        purpose: Purpose::Test,
        provider,
        to: masked(&to),
        ok: sent.is_ok(),
        failure: sent.as_ref().err().map(|error| error.failure),
        message: sent.as_ref().err().map(|error| error.message.clone()),
    };
    answer_with(MailTested {
        ok: sent.is_ok(),
        message: match &sent {
            Ok(_) => format!("Sent to {to}: look for it there, and in its spam folder."),
            Err(error) => error.message.clone(),
        },
        send,
    })
}
