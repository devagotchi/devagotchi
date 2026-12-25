//! The account page (`/account`): who the person is and how they sign in, the offer to secure
//! an account nobody secured yet, where their account stands on a hosted hub, the way to the
//! operator page for its staff, their machines and their account's latest steps.

use axum::{
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::Response,
};

use crate::AppState;
use crate::ui::web::pages::{Machine, escape, html, scripted, site, utc};
use crate::ui::web::routes::{Who, not_set_up, see_other, unavailable, who};

/// Who is looking at their account page, and what it shows them.
pub struct Viewer<'a> {
    pub subject: &'a str,
    pub name: Option<&'a str>,
    pub owner: bool,
    /// Signed in with the hub's own account (a passkey), not through Nomen.
    pub hub_account: bool,
    /// When an account nobody secured yet ends if unused: the page offers to secure it.
    pub unsecured_until: Option<u64>,
    /// The latest steps in the account's tenant, newest first.
    pub events: &'a [crate::identity::accounts::tenants::Event],
    /// The other sign-ins the offer to secure the account lists, ready to link.
    pub ways: &'a str,
    /// The sign-ins linked to the account (Google, GitHub, email, an OpenID Connect provider…).
    pub linked: &'a [crate::identity::accounts::identities::Linked],
    /// Its tenant's place on a hosted hub: waiting since when, or in since when.
    pub access: Option<&'a crate::commercial::tenancy::access::Access>,
    /// The name of the plan its tenant is on, when a plan holds it.
    pub plan: Option<&'a str>,
    /// The hosted hub's operator: the account page leads to the operator page.
    pub operator: bool,
    /// A secured hub account's Passkeys section (`own_passkeys::section`), ready to show.
    pub passkeys: &'a str,
    /// The section offers to add a passkey now: the hub's passkey script runs on the page.
    pub adding: bool,
}

/// Where the account stands on a hosted hub: on the early-access list since when, or in
/// since when and on which plan (`content/messages.json` `access`).
fn access_note(viewer: &Viewer<'_>) -> String {
    let Some(access) = viewer.access else {
        return String::new();
    };
    let site = site();
    let copy = &site.messages.access;
    if access.waiting {
        let since = access.waiting_since.map(utc).unwrap_or_default();
        let text = crate::site::Ctx::new(&site)
            .with("since", since)
            .inline(&copy.account_waiting);
        return format!("<p class=\"note\" id=\"access\" role=\"status\">{text}</p>");
    }
    match (viewer.plan, access.admitted_at) {
        (Some(plan), Some(at)) => {
            let text = crate::site::Ctx::new(&site)
                .with("since", utc(at))
                .with("plan", plan)
                .inline(&copy.account_admitted);
            format!("<p class=\"note\" id=\"access\">{text}</p>")
        }
        _ => String::new(),
    }
}

pub fn page(viewer: &Viewer<'_>, machines: &[Machine]) -> Response {
    let shown = viewer.name.unwrap_or(viewer.subject);
    let owner = if viewer.owner {
        "<p class=\"note\">You own this hub: you reach every machine on it.</p>"
    } else {
        ""
    };
    let operator = if viewer.operator {
        let site = site();
        format!(
            "<p class=\"note\" id=\"operator\">{}</p>",
            crate::site::Ctx::new(&site).inline(&site.messages.operator.account_link)
        )
    } else {
        String::new()
    };
    let rows: String = machines
        .iter()
        .map(|m| {
            let revoke = if m.owned && m.status != "revoked" {
                format!(
                    "<form method=\"post\" action=\"/machines/revoke\"><input type=\"hidden\" name=\"name\" value=\"{}\">\
<button class=\"deny\" type=\"submit\">Revoke</button></form>",
                    escape(&m.name)
                )
            } else {
                String::new()
            };
            format!(
                "<tr id=\"{n}\"><td>{n}</td><td>{}</td><td><span class=\"status {}\">{}</span></td><td>{}</td><td>{revoke}</td></tr>",
                if m.kind == "local" {
                    "On the hub's host"
                } else if m.owned {
                    "Added by you"
                } else {
                    "Linked machine"
                },
                m.status,
                escape(&crate::ui::web::app::home::status_word(m.status)),
                m.enrolled_at.map(utc).unwrap_or_else(|| "—".into()),
                n = escape(&m.name),
            )
        })
        .collect();
    let machines = if machines.is_empty() {
        "<p class=\"empty\">No machines yet. Add one below; a machine the hub operator links for you shows up here too.</p>".to_string()
    } else {
        format!(
            "<table><thead><tr><th>Machine</th><th>Where</th><th>Status</th><th>Enrolled</th><th></th></tr></thead><tbody>{rows}</tbody></table>"
        )
    };
    let add = "<h2>Add a machine</h2>\
<form method=\"post\" action=\"/machines/add\"><label>Name it (lowercase letters, digits, dashes)\
<input type=\"text\" name=\"name\" required maxlength=\"63\" pattern=\"[a-z0-9][a-z0-9\\-]{0,62}\" \
autocapitalize=\"none\" autocomplete=\"off\" spellcheck=\"false\" placeholder=\"lab\"></label>\
<p class=\"actions\"><button class=\"approve\" type=\"submit\">Get a one-time code</button></p></form>";
    let secure = viewer
        .unsecured_until
        .map(|until| {
            crate::commercial::tenancy::web::hosted::secure_offer(until, true, viewer.ways)
        })
        .unwrap_or_default();
    // A secured hub account: the sign-ins that reach it, and the others it may add.
    let sign_ins = if viewer.hub_account && viewer.unsecured_until.is_none() {
        let rows: String = viewer
            .linked
            .iter()
            .map(|linked| {
                format!(
                    "<li>{}{}</li>",
                    escape(&linked.provider),
                    linked
                        .email
                        .as_deref()
                        .map(|email| format!(" ({})", escape(email)))
                        .unwrap_or_default()
                )
            })
            .collect();
        let rows = if rows.is_empty() {
            "<li>Passkeys only</li>".to_string()
        } else {
            rows
        };
        format!(
            "<h2>How you sign in</h2><ul class=\"linked\">{rows}</ul>{}",
            viewer.ways
        )
    } else {
        String::new()
    };
    let history = if viewer.events.is_empty() {
        String::new()
    } else {
        let rows: String = viewer
            .events
            .iter()
            .map(|event| {
                format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                    utc(event.at),
                    escape(&event.event),
                    escape(&event.detail)
                )
            })
            .collect();
        format!(
            "<h2>Recent activity in your space</h2><table class=\"activity\"><thead><tr><th>When</th>\
<th>What</th><th></th></tr></thead><tbody>{rows}</tbody></table>"
        )
    };
    let body = format!(
        "<h1>Signed in as {}</h1>\
<p class=\"meta\">{kind} ID <code>{}</code></p>{owner}{operator}{access}{secure}\
<h2>Your machines</h2>{machines}{add}{sign_ins}{passkeys}{history}\
<form method=\"post\" action=\"/auth/logout\"><button type=\"submit\">Sign out</button></form>",
        escape(shown),
        escape(viewer.subject),
        access = access_note(viewer),
        passkeys = viewer.passkeys,
        kind = if viewer.hub_account {
            "Account".to_string()
        } else {
            format!("{} account", escape(site().label("nomen", "Nomen")))
        },
    );
    // The offer to secure the account, or to add another passkey, makes it on this page: the
    // hub's one passkey script runs here then, and only then.
    if viewer.unsecured_until.is_some() || viewer.adding {
        let mut response = scripted(StatusCode::OK, "Your account", &body, "/assets/passkey.js");
        // Its email form posts here: the browser sends that POST's true Origin only under
        // `same-origin`.
        response.headers_mut().insert(
            header::REFERRER_POLICY,
            HeaderValue::from_static("same-origin"),
        );
        response
    } else {
        html(StatusCode::OK, "Your account", &body)
    }
}

/// What the account page was sent back with: what happened to the person's passkeys.
#[derive(serde::Deserialize)]
pub(crate) struct AccountQuery {
    passkeys: Option<String>,
}

/// A secured hub account's Passkeys section, and whether it offers to add one now.
async fn passkeys_of(
    state: &AppState,
    headers: &HeaderMap,
    subject: &crate::identity::Subject,
    note: Option<&str>,
) -> (String, bool) {
    let Some(hub) = state
        .passkeys
        .as_ref()
        .filter(|_| subject.provisional_until.is_none())
    else {
        return (String::new(), false);
    };
    let accounts = hub.accounts();
    let token = crate::ui::web::cookie_value(headers, hub.session_cookie()).unwrap_or_default();
    let seen = accounts
        .passkeys_seen(&subject.id)
        .await
        .unwrap_or_default();
    let builtin = accounts.is_builtin(&subject.id).await.unwrap_or(false);
    let stepped_up = accounts
        .stepped_up(&subject.id, &token)
        .await
        .unwrap_or(false);
    let section = super::own_passkeys::section(&super::own_passkeys::Section {
        seen: &seen,
        stepped_up,
        builtin,
        note,
    });
    (section, stepped_up)
}

/// `GET /account`: the signed-in person's account page, with what it shows gathered here; signed
/// out, sign-in and back.
pub(crate) async fn show(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Query(query): axum::extract::Query<AccountQuery>,
) -> Response {
    match who(&state, &headers).await {
        Who::Person(subject) => {
            let (passkeys, adding) =
                passkeys_of(&state, &headers, &subject, query.passkeys.as_deref()).await;
            let machines = state.hub.machine_status(&subject).await;
            // A tenant's own history, on a hub with its own accounts: its chain only.
            let events = match (&state.passkeys, &subject.tenant) {
                (Some(hub), Some(tenant)) => {
                    hub.accounts().events(tenant, 12).await.unwrap_or_default()
                }
                _ => Vec::new(),
            };
            let linked = match &state.passkeys {
                Some(hub) => hub
                    .accounts()
                    .identities_of(&subject.id)
                    .await
                    .unwrap_or_default(),
                None => Vec::new(),
            };
            let mut ways = state
                .passkeys
                .as_ref()
                .map(|hub| hub.linking_ways())
                .unwrap_or_default();
            // A signed-in, durable account may create local credentials without an
            // external identity provider or a verified mailbox.
            if state.passkeys.is_some() && subject.provisional_until.is_none() {
                ways.push_str(&set_password_form());
            }
            // Early access and plans, on a hosted hub.
            let access = subject
                .access
                .as_ref()
                .filter(|_| state.hub.config.hosting().serves_customer_pages());
            let plan = state.hub.held_plan(&subject);
            page(
                &Viewer {
                    subject: &subject.id,
                    name: subject.name.as_deref(),
                    owner: state.hub.config.is_owner(&subject.id),
                    hub_account: state.passkeys.is_some(),
                    unsecured_until: subject
                        .provisional_until
                        .filter(|_| state.passkeys.is_some()),
                    events: &events,
                    ways: &ways,
                    linked: &linked,
                    access,
                    plan: plan.as_ref().map(|plan| plan.name.as_str()),
                    // The hosted hub's staff (anyone holding a permission): the way to Cloud Admin.
                    operator: state.passkeys.is_some()
                        && crate::identity::authz::http::on_staff(&state, &subject.id),
                    passkeys: &passkeys,
                    adding,
                },
                &machines,
            )
        }
        Who::SignedOut => see_other("/auth/login?return_to=/account", &[]),
        Who::Unavailable => unavailable(),
        Who::NotSetUp => not_set_up(),
    }
}

/// The account page's Set a password form (a hosted hub, `sign_in.rs`).
fn set_password_form() -> String {
    let words = &site().messages.sign_in;
    format!(
        "<form method=\"post\" action=\"/auth/password/set\" id=\"password\">\
<label>Login email <input type=\"email\" name=\"email\" required autocomplete=\"email\" maxlength=\"254\"></label>\
<p class=\"meta\">This is a login name, not a verified email address. Email recovery works only \
after you prove mailbox access using a sign-in link.</p>\
<label>Current password, if you have one <input type=\"password\" name=\"current\" autocomplete=\"current-password\"></label>\
<label>{} <input type=\"password\" name=\"password\" required autocomplete=\"new-password\"></label>\
<p class=\"actions\"><button class=\"button\" type=\"submit\">{}</button></p></form>",
        escape(&words.password),
        escape(&words.set_password)
    )
}
