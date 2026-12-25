//! A fresh claim link by email's typed endpoint (ADR 0020, amended 2026-12-23), behind the claim
//! page's "Email me a fresh claim link" (`apps/web/src/routes/(access)/claim/`):
//!
//! - [`IDENTITY_CLAIM_MAIL`]: a new one-hour claim link, mailed to the install's owner address and
//!   only to it; the answer says only that a link is on its way if the hub has that address. It is
//!   added beside the live links, so the one the installing AI pasted keeps working until its own
//!   hour is up and a stranger asking ends nothing; claiming with any one spends them all, and only
//!   `claim-link --new` on the server revokes them. Refused with three links live (one is already on
//!   its way), once the hub is claimed, on a hub whose config names its owner, past the hourly
//!   limits, and where the hub has no owner address or no mail (the page says so before anyone
//!   asks: `ClaimAnswer::mail`).
//!
//! The link is never in an answer or a log; the code's issue is on the home tenant's chain
//! (`account.claim_mailed`) and the hub's audit (`account.claim_code`, via `email`).

use axum::{
    Router,
    extract::State,
    http::{Extensions, HeaderMap, StatusCode},
    response::Response,
    routing::post,
};
use devagotchi_contracts::{Endpoint, HttpMethod};

use super::super::http::{AI, answer, audited, own, refused};
use super::super::model::{CLAIM_PATH, ClaimMailed};
use crate::AppState;
use crate::identity::http::{refuse, unavailable};

/// `identity_claim_mail`.
pub const IDENTITY_CLAIM_MAIL: Endpoint = Endpoint {
    name: "identity_claim_mail",
    method: HttpMethod::Post,
    path: "/api/v1/identity/claim/mail",
    input: None,
    output: "ClaimMailed",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "not_here",
        "claimed",
        "no_owner_email",
        "no_mail",
        "already_sent",
        "rate_limited",
        "mail_failed",
        "issuer_unavailable",
    ],
    ai: AI,
    gate: None,
};

/// What the person needs when the hub has no owner address: the install's.
const NO_OWNER_EMAIL: &str = "This hub was installed without its owner's email address, so it cannot email a claim link. Whoever installed it can add the address (install.sh --owner-email) or print a fresh link on its server (claim-link --new).";
/// What the person needs when the hub cannot send mail.
const NO_MAIL: &str = "This hub cannot send email yet, so it cannot email a claim link. Whoever installed it can give it a mail account (install.sh --email-from, or providers connect smtp) or print a fresh link on its server (claim-link --new).";

/// [`IDENTITY_CLAIM_MAIL`].
pub async fn identity_claim_mail(
    State(state): State<AppState>,
    extensions: Extensions,
    headers: HeaderMap,
) -> Response {
    let hub = match own(&state, &headers, true, CLAIM_PATH) {
        Ok(hub) => hub,
        Err(refusal) => return refusal,
    };
    if !state.hub.config.claim_allowed() {
        return refuse(
            StatusCode::FORBIDDEN,
            "not_here",
            "This hub's owner was set when it was installed: it is not claimed in a browser.",
            "/auth/login",
        );
    }
    let mail = hub.mail().clone();
    if !mail.available() {
        return refuse(StatusCode::CONFLICT, "no_mail", NO_MAIL, CLAIM_PATH);
    }
    let Some(kept) = hub.claim_file().map(std::path::Path::to_path_buf) else {
        return unavailable();
    };
    let address =
        crate::commercial::tenancy::web::hosted::client_address(&state, &extensions, &headers);
    let accounts = hub.accounts().clone();
    // The code, its limits and its chain row finish together even if the browser goes away.
    let done = tokio::spawn(async move { accounts.mail_claim_code(&kept, address).await }).await;
    let mailed = match done {
        Ok(Ok(mailed)) => mailed,
        Ok(Err(error)) if error.code == "no_owner_email" => {
            return refuse(
                StatusCode::CONFLICT,
                "no_owner_email",
                NO_OWNER_EMAIL,
                CLAIM_PATH,
            );
        }
        Ok(Err(error)) if error.code == "already_sent" => {
            return refuse(
                StatusCode::TOO_MANY_REQUESTS,
                "already_sent",
                "A claim link is already on its way to the owner's address. Open the newest email: each link works for its own hour, and this hub keeps at most three working at once.",
                CLAIM_PATH,
            );
        }
        Ok(Err(error)) if error.code == "rate_limited" => {
            return refuse(
                StatusCode::TOO_MANY_REQUESTS,
                "rate_limited",
                "A claim link was emailed too often in the last hour. Each link sent works for its own hour; ask again in an hour.",
                CLAIM_PATH,
            );
        }
        Ok(Err(error)) => return refused(&error, CLAIM_PATH),
        Err(_) => return unavailable(),
    };
    if let Err(refusal) = audited(&state, "hub", "email", "account.claim_code").await {
        return refusal;
    }
    let link = match crate::identity::cli::link_of(
        hub.accounts().store(),
        &state.hub.config,
        &mailed.claim,
    )
    .await
    {
        Ok(link) => link,
        Err(error) => return refused(&error, CLAIM_PATH),
    };
    let minutes = hub.accounts().claim_minutes();
    let site = hub.site();
    let product = site.name();
    let body = format!(
        "Someone asked this {product} hub's claim page for a fresh claim link. It comes to this \
address because the hub was installed with it as its owner's.\n\n\
Open this link within {minutes} minutes to claim the hub. Any earlier claim link you have still \
works until its own time is up; the first one used claims the hub and ends the rest:\n\n{link}\n\n\
On it you choose the password of the hub's built-in account (username admin), then make your own \
account.\n\n\
If you did not ask, nothing happens unless the link is opened, and it stops working in \
{minutes} minutes.\n",
        link = link.link,
    );
    let subject = format!("Your link to claim your {product} hub");
    // Sent now, so the page tells the truth when the mail server refuses.
    if let Err(error) = mail
        .send(
            crate::clients::notify::mail::model::Purpose::ClaimLink,
            &mailed.to,
            &subject,
            &body,
        )
        .await
    {
        tracing::warn!(target: "hub", "a claim link email was not sent: {error}");
        return refuse(
            StatusCode::BAD_GATEWAY,
            "mail_failed",
            "This hub could not send the email: its mail server refused or did not answer. Whoever installed it can check its mail (check-mail) or print the link on its server (claim-link).",
            CLAIM_PATH,
        );
    }
    tracing::info!(target: "hub", "a fresh claim link was emailed to the install's owner address");
    answer(ClaimMailed { minutes })
}

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route(IDENTITY_CLAIM_MAIL.path, post(identity_claim_mail))
}
