//! Into an account once a sign-in proved it (`providers::finish`, `sign_in.rs`): the
//! browser's session goes on if it is already that account's, else a new session opens,
//! and the browser goes back where it was going, with any other cookies the sign-in sets.
//! A hosted hub's staff get the panel's own session beside it, in a cookie of its own
//! (ADR 0011), which the panel alone reads (`HubSignIn::staff_who`).

use std::sync::Arc;

use axum::{http::HeaderMap, response::Response};

use crate::identity::{Subject, accounts::Account};
use crate::ui::web::cookie_value;
use crate::{identity::web::passkeys::HubSignIn, ui::web::routes::see_other};

impl HubSignIn {
    /// The panel's own session cookie (ADR 0011): a staff member's session as staff, apart from
    /// their session as a customer, short-lived and sent only by this hub's own pages.
    pub fn staff_cookie(&self) -> &'static str {
        if self.secure() {
            "__Host-dg_staff"
        } else {
            "dg_staff"
        }
    }

    /// The session behind cookie `name` of this request, when it is good where the request came
    /// (`tenancy::hosts::http::session_here`) and is a staff session exactly when `staff`.
    pub(crate) async fn session_in(
        &self,
        headers: &HeaderMap,
        name: &str,
        staff: bool,
    ) -> Result<Option<Subject>, ()> {
        let Some(token) = cookie_value(headers, name) else {
            return Ok(None);
        };
        let accounts = self.accounts().clone();
        match tokio::spawn(async move { accounts.session(&token).await }).await {
            Ok(Ok(Some(session)))
                if session.staff == staff
                    && crate::commercial::tenancy::hosts::http::session_here(&session) =>
            {
                let subject = self.accounts().subject(&session.account, "passkey");
                // The request is this account's: its trace says so (`ops::observe::traces`).
                crate::ops::observe::traces::service::note(&subject.id, subject.tenant.as_deref());
                Ok(Some(subject))
            }
            Ok(Ok(_)) => Ok(None),
            Ok(Err(error)) => {
                tracing::error!(target: "hub", "account store: {}", error.message);
                Err(())
            }
            Err(_) => Err(()),
        }
    }

    /// The staff member behind this request's panel session (its own cookie), when they are on
    /// the staff still. `Err` when the store failed.
    pub async fn staff_who(&self, headers: &HeaderMap) -> Result<Option<Subject>, ()> {
        Ok(self
            .session_in(headers, self.staff_cookie(), true)
            .await?
            .filter(|subject| self.on_staff(&subject.id)))
    }

    /// Whether `id` runs this hosted hub: it holds a permission (the owner holds them all;
    /// `Authz::on_staff`, as `crate::identity::authz::http::on_staff` answers a request).
    pub(crate) fn on_staff(&self, id: &str) -> bool {
        let config = self.config();
        self.accounts()
            .authz()
            .on_staff(config.hosting().is_hosted(), config.is_owner(id), id)
    }

    /// The panel's session for `account` when it is on a hosted hub's staff, as a `Set-Cookie`
    /// value: opened beside the session a sign-in just opened, so the panel has its own. None for
    /// anyone else, and on a hub with one owner (who has no panel apart from their pages).
    pub(crate) async fn staff_cookie_for(&self, account: &str) -> Option<String> {
        if !self.config().hosting().keeps_staff_sessions() || !self.on_staff(account) {
            return None;
        }
        match self.accounts().open_staff_session(account).await {
            Ok(token) => Some(self.cookie(
                self.staff_cookie(),
                &token,
                crate::identity::accounts::sessions::STAFF_MAX_SECS,
            )),
            Err(error) => {
                tracing::error!(target: "hub", "account store: {}", error.message);
                None
            }
        }
    }

    /// The cookies a sign-out clears: the session's and the panel's.
    pub(crate) fn signed_out_cookies(&self) -> [String; 2] {
        [
            self.cookie(self.session_cookie(), "", 0),
            self.cookie(self.staff_cookie(), "", 0),
        ]
    }

    /// Whether this request is signed in as far as it needs: a session, and for a hosted hub's
    /// staff the panel's session too. A staff member without one signs in again.
    pub(crate) async fn signed_in_fully(&self, headers: &HeaderMap) -> bool {
        match self.who(headers).await {
            Ok(Some(subject)) => {
                !(self.config().hosting().keeps_staff_sessions() && self.on_staff(&subject.id))
                    || matches!(self.staff_who(headers).await, Ok(Some(_)))
            }
            _ => false,
        }
    }
}

pub(crate) async fn open_and_return(
    hub: &Arc<HubSignIn>,
    current: Option<&Subject>,
    account: &Account,
    return_to: &str,
    extra_cookies: &[String],
) -> Response {
    if account.owner {
        hub.learn_owner_of(&account.id);
    }
    // Still the same account: the session goes on, and a staff member signing in again gets the
    // panel's session anew.
    if current.is_some_and(|c| c.id == account.id) {
        let mut cookies: Vec<String> = hub
            .staff_cookie_for(&account.id)
            .await
            .into_iter()
            .collect();
        cookies.extend_from_slice(extra_cookies);
        return see_other(return_to, &cookies);
    }
    match signed_in_as(hub, account).await {
        Ok(mut cookies) => {
            cookies.extend_from_slice(extra_cookies);
            see_other(return_to, &cookies)
        }
        Err(error) => {
            tracing::error!(target: "hub", "account store: {}", error.message);
            crate::ui::web::routes::unavailable()
        }
    }
}

/// A new browser session for `account`, as the cookies that carry it: its session, and the
/// panel's own beside it when it is on a hosted hub's staff (ADR 0011). What a sign-in answered
/// as JSON sets (the claim, the master account, a sign-up: `identity::onboarding`).
pub(crate) async fn signed_in_as(
    hub: &Arc<HubSignIn>,
    account: &Account,
) -> Result<Vec<String>, devagotchi_contracts::BridgeError> {
    if account.owner {
        hub.learn_owner_of(&account.id);
    }
    let token = hub.accounts().open_session(&account.id, None).await?;
    let mut cookies = vec![hub.cookie(
        hub.session_cookie(),
        &token,
        crate::identity::accounts::sessions::SESSION_MAX_SECS,
    )];
    cookies.extend(hub.staff_cookie_for(&account.id).await);
    Ok(cookies)
}

/// A page whose form signs in and returns to `return_to`: when that is an AI app's authorize
/// request, the browser follows the answer on to the app's redirect address, which the
/// page's `form-action` must name too (a browser holds a form's redirects to it).
pub(crate) fn form_may_return(response: &mut Response, return_to: &str) {
    let Some(query) = return_to.strip_prefix("/oauth/authorize?") else {
        return;
    };
    let redirect = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("redirect_uri="));
    let decoded = redirect.and_then(|value| {
        percent_encoding::percent_decode_str(value)
            .decode_utf8()
            .ok()
    });
    let Some(origin) = decoded.and_then(|uri| super::passkeys::origin_of(&uri)) else {
        return;
    };
    let headers = response.headers_mut();
    let policy = headers
        .get(axum::http::header::CONTENT_SECURITY_POLICY)
        .and_then(|v| v.to_str().ok());
    let Some(policy) = policy.map(|p| {
        p.replace(
            "form-action 'self'",
            &format!("form-action 'self' {origin}"),
        )
    }) else {
        return;
    };
    if let Ok(value) = axum::http::HeaderValue::from_str(&policy) {
        headers.insert(axum::http::header::CONTENT_SECURITY_POLICY, value);
    }
}
