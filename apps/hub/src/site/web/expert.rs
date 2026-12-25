//! `/expert`: the site's Talk to an expert page (POA&M 317), for someone who is not technical.
//! Its words are the site's: the page's own Markdown (`content/expert.md`) and the form's
//! (`messages.json` `expert`). It is drawn as the other public pages are (`public.rs`: no sign-in,
//! no script), with its form after its words; the form posts here, and a request it sends is the
//! feedback domain's (`feedback::requests`: checked, held to the hour's limits, kept, listed in
//! Cloud Admin › Requests, mailed to the hub's owner when the hub sends mail). A request that is
//! refused draws the page again with what was typed and the site's words for why; one that is
//! kept goes on to `/expert?sent=1`, which says what happens next.
//!
//! The page takes requests only on a hosted hub, whose staff read them in Cloud Admin. Any other
//! hub sends its visitors on to where its site says experts are (`site.json` `links.expert`), or
//! has no such page.

use axum::{
    Form,
    extract::{Query, State},
    http::{Extensions, HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;

use super::public::drawn;
use crate::AppState;
use crate::ops::feedback::requests::model::{
    Ask, BUILDS_MAX, COMPANY_MAX, ExpertCopy, MESSAGE_MAX, NAME_MAX, PAGE_PATH, RequestKind,
};
use crate::ops::feedback::requests::service::{self, Requests};
use crate::site::Ctx;
use crate::ui::web::pages::{self, escape};

/// What the page's address asks: the answer after sending, or a kind of help to start from.
#[derive(Debug, Default, Deserialize)]
pub struct Shown {
    #[serde(default)]
    sent: Option<String>,
    #[serde(default)]
    kind: Option<String>,
}

/// Where this hub's visitors go instead: nowhere on a hosted hub with its own accounts (the page is
/// here); else the site's `links.expert`, unless that is this hub; else no such page.
fn elsewhere(state: &AppState) -> Option<Response> {
    let config = &state.hub.config;
    if config.hosting().is_hosted() && state.passkeys.is_some() {
        return None;
    }
    let here = config.public_url.trim_end_matches('/');
    let site = config.site();
    Some(match site.link("expert") {
        Some(there) if !there.starts_with(&format!("{here}/")) && there != here => {
            crate::ui::web::routes::see_other(there, &[])
        }
        _ => pages::message(
            StatusCode::NOT_FOUND,
            "Not found",
            "There is no such page.",
            None,
        ),
    })
}

/// `GET /expert`: the page, with its form, or with the answer after sending.
pub async fn page(State(state): State<AppState>, Query(shown): Query<Shown>) -> Response {
    if let Some(away) = elsewhere(&state) {
        return away;
    }
    let edits = match super::public::edits(&state).await {
        Ok(edits) => edits,
        Err(page) => return page,
    };
    let site = state.hub.config.site();
    let words = &site.messages.expert;
    let ctx = Ctx::new(&site);
    let more = if shown.sent.is_some() {
        sent(&ctx, words)
    } else {
        let ask = Ask {
            kind: shown.kind.unwrap_or_default(),
            ..Ask::default()
        };
        form(&ctx, words, &ask, None)
    };
    drawn(&state, "expert", StatusCode::OK, &more, &edits)
}

/// `POST /expert`: the form sent. Kept, it goes on to the answer; refused, the page again.
pub async fn ask(
    State(state): State<AppState>,
    extensions: Extensions,
    headers: HeaderMap,
    Form(ask): Form<Ask>,
) -> Response {
    if let Some(away) = elsewhere(&state) {
        return away;
    }
    let edits = match super::public::edits(&state).await {
        Ok(edits) => edits,
        Err(page) => return page,
    };
    let again = |status: StatusCode, code: &str| {
        let site = state.hub.config.site();
        let words = &site.messages.expert;
        let ctx = Ctx::new(&site);
        let more = form(&ctx, words, &ask, Some(words.refusals.of(code)));
        drawn(&state, "expert", status, &more, &edits)
    };
    if !crate::ui::web::from_this_hub(&headers, &state.hub.config) {
        return again(StatusCode::FORBIDDEN, "not_from_this_hub");
    }
    let checked = match service::check(&ask) {
        Ok(checked) => checked,
        Err(error) => return again(StatusCode::BAD_REQUEST, &error.code),
    };
    let (Some(requests), Some(hub)) = (Requests::of(&state), state.passkeys.clone()) else {
        return again(StatusCode::SERVICE_UNAVAILABLE, "unavailable");
    };
    let address =
        crate::commercial::tenancy::web::hosted::client_address(&state, &extensions, &headers);
    let id = match requests
        .ask(&checked, address, crate::engine::system::now_secs())
        .await
    {
        Ok(id) => id,
        Err(error) if error.code == "rate_limited" => {
            return again(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
        }
        Err(error) => {
            tracing::error!(target: "hub", "a request for an expert was not kept: {}", error.message);
            return again(StatusCode::SERVICE_UNAVAILABLE, "unavailable");
        }
    };
    let config = state.hub.config.clone();
    // Sent after the answer: how long the mail server takes says nothing to the visitor.
    tokio::spawn(async move { service::tell_owner(&config, hub.mail(), &checked, &id).await });
    crate::ui::web::routes::see_other(&format!("{PAGE_PATH}?sent=1"), &[])
}

/// After sending: what happens next, where the form was (its heading's id, which the form posts
/// to and the answer's address keeps).
fn sent(ctx: &Ctx, words: &ExpertCopy) -> String {
    format!(
        "<section class=\"expert-sent\" role=\"status\" aria-labelledby=\"expert-form\">\
<h2 id=\"expert-form\">{}</h2><p>{}</p><p>{}</p></section>",
        escape(&ctx.plain(&words.sent_title)),
        ctx.inline(&words.sent),
        ctx.inline(&words.sent_next),
    )
}

/// One field a person types in: its label, `(optional)` when it may stay empty, and its hint.
struct Field<'a> {
    name: &'static str,
    label: &'a str,
    hint: Option<&'a str>,
    value: &'a str,
    max: usize,
    /// The input's `type` and `autocomplete`; `None` for the text area.
    input: Option<(&'static str, &'static str)>,
    required: bool,
}

fn field(ctx: &Ctx, words: &ExpertCopy, field: &Field) -> String {
    let optional = if field.required {
        String::new()
    } else {
        format!(
            " <span class=\"optional\">({})</span>",
            escape(&ctx.plain(&words.optional))
        )
    };
    let (hint, described) = match field.hint {
        Some(hint) => (
            format!(
                "<span class=\"hint\" id=\"expert-{}-hint\">{}</span>",
                field.name,
                escape(&ctx.plain(hint))
            ),
            format!(" aria-describedby=\"expert-{}-hint\"", field.name),
        ),
        None => (String::new(), String::new()),
    };
    let required = if field.required { " required" } else { "" };
    let control = match field.input {
        Some((kind, autocomplete)) => format!(
            "<input type=\"{kind}\" name=\"{}\" id=\"expert-{}\" autocomplete=\"{autocomplete}\" \
maxlength=\"{}\" value=\"{}\"{required}{described}>",
            field.name,
            field.name,
            field.max,
            escape(field.value)
        ),
        None => format!(
            "<textarea name=\"{}\" id=\"expert-{}\" rows=\"6\" maxlength=\"{}\"{required}{described}>{}</textarea>",
            field.name,
            field.name,
            field.max,
            escape(field.value)
        ),
    };
    format!(
        "<div class=\"expert-field\"><label for=\"expert-{}\">{}{optional}</label>{hint}{control}</div>",
        field.name,
        escape(&ctx.plain(field.label))
    )
}

/// The form, filled with `ask` (what was typed, or the kind the address names), and `refused`,
/// the site's words for why it was not kept. It posts to its own heading, so a refusal opens on it.
fn form(ctx: &Ctx, words: &ExpertCopy, ask: &Ask, refused: Option<&str>) -> String {
    let notice = refused
        .map(|why| {
            format!(
                "<div class=\"expert-refused\" role=\"alert\"><p><strong>{}</strong></p><p>{}</p></div>",
                escape(&ctx.plain(&words.refused_title)),
                escape(&ctx.plain(why))
            )
        })
        .unwrap_or_default();
    let kinds: String = RequestKind::ALL
        .into_iter()
        .map(|kind| {
            let copy = words.kinds.of(kind);
            let checked = if ask.kind == kind.as_str() {
                " checked"
            } else {
                ""
            };
            format!(
                "<label class=\"expert-kind\"><input type=\"radio\" name=\"kind\" value=\"{}\" required{checked}>\
<span class=\"expert-kind-words\"><span class=\"expert-kind-label\">{}</span><span class=\"expert-kind-text\">{}</span></span></label>",
                kind.as_str(),
                escape(&ctx.plain(&copy.label)),
                ctx.inline(&copy.text)
            )
        })
        .collect();
    let fields: String = [
        Field {
            name: "name",
            label: &words.name,
            hint: None,
            value: &ask.name,
            max: NAME_MAX,
            input: Some(("text", "name")),
            required: true,
        },
        Field {
            name: "email",
            label: &words.email,
            hint: Some(&words.email_hint),
            value: &ask.email,
            max: 254,
            input: Some(("email", "email")),
            required: true,
        },
        Field {
            name: "message",
            label: &words.message,
            hint: Some(&words.message_hint),
            value: &ask.message,
            max: MESSAGE_MAX,
            input: None,
            required: true,
        },
        Field {
            name: "company",
            label: &words.company,
            hint: None,
            value: &ask.company,
            max: COMPANY_MAX,
            input: Some(("text", "organization")),
            required: false,
        },
        Field {
            name: "builds",
            label: &words.builds,
            hint: Some(&words.builds_hint),
            value: &ask.builds,
            max: BUILDS_MAX,
            input: Some(("text", "off")),
            required: false,
        },
    ]
    .iter()
    .map(|each| field(ctx, words, each))
    .collect();
    format!(
        "<section class=\"expert\" aria-labelledby=\"expert-form\"><h2 id=\"expert-form\">{}</h2>{notice}\
<form class=\"expert-form\" method=\"post\" action=\"{PAGE_PATH}#expert-form\">\
<fieldset class=\"expert-kinds\"><legend>{}</legend>{kinds}</fieldset>{fields}\
<div class=\"expert-trap\" aria-hidden=\"true\"><label for=\"expert-leave-empty\">{}</label>\
<input type=\"text\" name=\"leave_empty\" id=\"expert-leave-empty\" tabindex=\"-1\" autocomplete=\"off\" value=\"\"></div>\
<p class=\"meta\">{}</p><p><button class=\"button primary\" type=\"submit\">{}</button></p></form></section>",
        escape(&ctx.plain(&words.form_title)),
        escape(&ctx.plain(&words.kind)),
        escape(&ctx.plain(&words.trap)),
        ctx.inline(&words.privacy),
        escape(&ctx.plain(&words.submit)),
    )
}
