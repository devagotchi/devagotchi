//! Sign in with a link sent by email (`auth.email`), on a hub with its own accounts. The link
//! proves the mailbox because it arrives out of band: no answer of the hub's contains it,
//! and every answer is the same whether or not the address has an account here. The store
//! side is `identity/accounts/email.rs`.
//!
//! - `POST /auth/email` (`email`, and `link=1` from the account page to add the address to
//!   the signed-in account) mails `<public_url>/auth/email#<token>`. The token is after `#`,
//!   so it reaches no request line and no log.
//! - `GET /auth/email` is the page the link opens. Its one button posts the token (the
//!   hub's script moves it out of the address bar), so a mail scanner that fetches links
//!   spends nothing.
//! - `POST /auth/email/verify` spends it and goes on into the account, as any sign-in does
//!   (`providers::finish`).

use std::sync::Arc;

use axum::{
    Form,
    extract::State,
    http::{Extensions, HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;

use super::passkeys;
use crate::{
    AppState,
    clients::notify::mail::{model::Purpose, service::Mail},
    identity::accounts::{email::normalize_email, identities::Proven},
};
use crate::{
    identity::web::passkeys::HubSignIn,
    ui::web::{pages, safe_return_to},
};

/// What tells a tenant it was let in (early access, `tenancy/access/`): the site's email
/// (`content/messages.json` `access.admitted_email`) to the first verified address among its
/// sign-ins, sent in the background. A tenant with none hears nothing by mail; its account
/// page says it is in.
pub(crate) fn announce_admissions(
    mail: Arc<Mail>,
    config: Arc<crate::engine::config::HubConfig>,
) -> crate::commercial::tenancy::access::Announce {
    Arc::new(
        move |admitted: crate::commercial::tenancy::access::Admitted| {
            let Some(to) = admitted.email.filter(|_| mail.available()) else {
                return;
            };
            let mail = mail.clone();
            let Ok(runtime) = tokio::runtime::Handle::try_current() else {
                return;
            };
            let config = config.clone();
            runtime.spawn(async move {
                let account = format!("{}/account", config.public_url.trim_end_matches('/'));
                let (subject, body) = config.site().admitted_email(&account);
                if let Err(why) = mail.send(Purpose::Admitted, &to, &subject, &body).await {
                    tracing::warn!(
                        target: "hub", "the email that tenant {} is in was not sent: {why}",
                        admitted.tenant
                    );
                }
            });
        },
    )
}

/// The form a sign-in page offers when the hub can mail links.
pub fn form(return_to: &str, link: bool) -> String {
    format!(
        "<form method=\"post\" action=\"/auth/email\"><label>Email me a sign-in link \
<input type=\"email\" name=\"email\" required autocomplete=\"email\" maxlength=\"254\" \
placeholder=\"you@example.com\"></label><input type=\"hidden\" name=\"return_to\" value=\"{}\">{}\
<p class=\"actions\"><button class=\"button\" type=\"submit\">Send the link</button></p></form>",
        pages::escape(safe_return_to(return_to)),
        if link {
            "<input type=\"hidden\" name=\"link\" value=\"1\">"
        } else {
            ""
        }
    )
}

#[derive(Deserialize)]
pub struct Ask {
    pub(crate) email: String,
    #[serde(default)]
    pub(crate) return_to: Option<String>,
    #[serde(default)]
    pub(crate) link: Option<String>,
}

fn sent() -> Response {
    pages::message(
        StatusCode::OK,
        "Check your email",
        "If that address can sign in here, a link is on its way. It works once, for 15 minutes; open it in this browser.",
        None,
    )
}

/// `POST /auth/email`: mail a sign-in link. The answer is the same for every address.
pub async fn ask(
    State(state): State<AppState>,
    headers: HeaderMap,
    extensions: Extensions,
    Form(form): Form<Ask>,
) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return crate::ui::web::routes::not_set_up();
    };
    if !hub.mail().available() {
        return pages::message(
            StatusCode::NOT_FOUND,
            "No email sign-in here",
            "This hub does not send sign-in links.",
            None,
        );
    }
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Ask for the link on this hub's own page.",
            None,
        );
    }
    let Some(email) = normalize_email(&form.email) else {
        return pages::message(
            StatusCode::BAD_REQUEST,
            "That is not an email address",
            "Check it and try again.",
            Some(("/auth/login", "Back")),
        );
    };
    // Adding the address to an account takes being signed in to it.
    let account = if form.link.as_deref() == Some("1") {
        match hub.who(&headers).await {
            Ok(Some(person)) => Some(person.id),
            Ok(None) => {
                return crate::ui::web::routes::see_other("/auth/login?return_to=/account", &[]);
            }
            Err(()) => return crate::ui::web::routes::unavailable(),
        }
    } else {
        None
    };
    let address =
        crate::commercial::tenancy::web::hosted::client_address(&state, &extensions, &headers);
    let token = match hub
        .accounts()
        .issue_email_link(
            &email,
            account.as_deref(),
            address,
            hub.mail().per_address(),
        )
        .await
    {
        Ok(token) => token,
        Err(error) if error.code == "rate_limited" => {
            return pages::message(
                StatusCode::TOO_MANY_REQUESTS,
                "Too many links just now",
                &error.message,
                None,
            );
        }
        Err(error) => {
            tracing::error!(target: "hub", "account store: {}", error.message);
            return crate::ui::web::routes::unavailable();
        }
    };
    let return_to =
        safe_return_to(form.return_to.as_deref().unwrap_or(crate::ui::web::ROOT)).to_string();
    let link = format!(
        "{}/auth/email?return_to={}#{token}",
        hub.public_url(),
        crate::ui::web::encode(&return_to)
    );
    let hub_for_mail: Arc<HubSignIn> = hub.clone();
    // Sent after the answer: how long the mail server takes says nothing to the asker.
    tokio::spawn(async move {
        let (subject, body) = hub_for_mail.site().sign_in_email(&link);
        if let Err(why) = hub_for_mail
            .mail()
            .send(Purpose::SignInLink, &email, &subject, &body)
            .await
        {
            tracing::warn!(target: "hub", "a sign-in link was not sent: {why}");
        }
    });
    sent()
}

#[derive(Deserialize)]
pub struct Opened {
    return_to: Option<String>,
}

/// `GET /auth/email#<token>`: the page the link opens; its button posts the token.
pub async fn page(
    State(state): State<AppState>,
    axum::extract::Query(opened): axum::extract::Query<Opened>,
) -> Response {
    if state
        .passkeys
        .as_ref()
        .is_none_or(|hub| !hub.mail().available())
    {
        return pages::message(
            StatusCode::NOT_FOUND,
            "No email sign-in here",
            "This hub does not send sign-in links.",
            None,
        );
    }
    let return_to = safe_return_to(opened.return_to.as_deref().unwrap_or(crate::ui::web::ROOT));
    passkeys::scripted(
        "Sign in",
        &format!(
            "<h1>Sign in</h1><p>Continue to sign in with the link from your email.</p>\
<form method=\"post\" action=\"/auth/email/verify\"><input type=\"hidden\" id=\"email-token\" name=\"token\" value=\"\">\
<input type=\"hidden\" name=\"return_to\" value=\"{}\">\
<p class=\"actions\"><button class=\"button primary\" type=\"submit\">Continue</button></p></form>\
<noscript><p>This page needs JavaScript to read the link.</p></noscript>",
            pages::escape(return_to)
        ),
    )
}

#[derive(Deserialize)]
pub struct Verify {
    token: String,
    #[serde(default)]
    return_to: Option<String>,
}

/// `POST /auth/email/verify`: the link spent, and on into the account it reaches.
pub async fn verify(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Verify>,
) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return crate::ui::web::routes::not_set_up();
    };
    if !hub.mail().available() {
        return pages::message(
            StatusCode::NOT_FOUND,
            "No email sign-in here",
            "This hub does not send sign-in links.",
            None,
        );
    }
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Use the link's own page.",
            None,
        );
    }
    let spent = match hub.accounts().spend_email_link(form.token.trim()).await {
        Ok(spent) => spent,
        Err(error) if error.code == "invalid_link" => {
            return pages::message(
                StatusCode::BAD_REQUEST,
                "This link has expired",
                "It was used already, or is more than 15 minutes old. Ask for a new one.",
                Some(("/auth/login", "Sign in")),
            );
        }
        Err(error) => {
            tracing::error!(target: "hub", "account store: {}", error.message);
            return crate::ui::web::routes::unavailable();
        }
    };
    let proven = Proven {
        provider: "email".into(),
        subject: spent.email.clone(),
        verified_email: Some(spent.email.clone()),
        name: None,
    };
    let return_to =
        safe_return_to(form.return_to.as_deref().unwrap_or(crate::ui::web::ROOT)).to_string();
    match spent.account {
        // Sent to add the address to an account: only in a browser signed in to it.
        Some(account) => match hub.who(&headers).await {
            Ok(Some(person)) if person.id == account => {
                super::providers::finish(&hub, &headers, &proven, true, &return_to, &[]).await
            }
            Ok(_) => pages::message(
                StatusCode::FORBIDDEN,
                "Open it where you asked for it",
                "This link adds the address to an account; open it in the browser that is signed in to that account.",
                None,
            ),
            Err(()) => crate::ui::web::routes::unavailable(),
        },
        None => super::providers::finish(&hub, &headers, &proven, false, &return_to, &[]).await,
    }
}
