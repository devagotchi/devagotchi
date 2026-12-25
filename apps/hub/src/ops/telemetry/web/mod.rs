//! `/admin/telemetry`, for the hub's owner: whether telemetry is on and why, how a deploy turns
//! it off, this install's id in full with what it is and is not tied to, and the way to replace
//! it (`POST /admin/telemetry/install/reset`, behind a confirm step of the page's own), the
//! report as it stands now (exactly what would be sent, but for its random id), and every report
//! made, each with what was sent and what sending did. On a hub that receives, the totals of the
//! reports received. Server-rendered, no script.

use std::collections::BTreeMap;

use axum::{
    Router,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::{get, post},
};

use super::{FIRST_SEND_AFTER, HOW_OFF, Status, day_of, http, model, store};
use crate::{
    AppState,
    ops::settings::web::owner::required as owner,
    ui::web::{
        pages::{self, Tab, escape},
        routes::unavailable,
    },
};

/// Where a receiving hub takes other hubs' reports: under the API, which every name of the hub
/// answers and none sends on (ADR 0011), so the site's own name is a receiver's address.
pub(crate) const REPORTS: &str = "/api/v1/telemetry/reports";

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/telemetry", get(page))
        .route("/admin/telemetry/install/reset", post(reset))
        .route(REPORTS, post(http::take))
}

/// The line `/admin` shows in "Data and signals".
pub(crate) fn admin_line(state: &AppState) -> String {
    format!(
        "<p><a href=\"/admin/telemetry\">Telemetry: {}</a></p>",
        escape(&super::status(&state.hub.config).words())
    )
}

fn pretty(body: &str) -> String {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|value| serde_json::to_string_pretty(&value).ok())
        .unwrap_or_else(|| body.to_string())
}

/// Today's report so far: what the pass has folded and what is counted since.
async fn so_far(state: &AppState, now: u64) -> devagotchi_contracts::BridgeResult<model::Report> {
    let store = state.hub.audit.store();
    let started = store::started_at(store, now).await?;
    let today = day_of(now);
    let mut made = model::Made {
        counts: store::counts(store, &today).await?,
        machines: crate::machines::devices::Devices::new(store.clone())
            .platforms()
            .await?,
        boards: store::boards(store).await?,
    };
    for ((day, kind, key), count) in state.hub.audit.telemetry.peek() {
        if day == today {
            made.counts.push((kind.to_string(), key, count));
        }
    }
    let tools = model::declared_tools();
    let mut origin = super::service::origin();
    if origin.hub.is_none() {
        origin.hub = Some(store::install_id(store, now).await?);
    }
    origin.edition = Some(super::service::edition(&state.hub.config));
    let making = model::Making {
        id: "0".repeat(32),
        day: &today,
        now,
        origin: &origin,
        host: model::this_host(started, now),
    };
    Ok(model::make(making, &made, &tools))
}

fn reports_table(reports: &[store::Stored]) -> String {
    if reports.is_empty() {
        return "<p class=\"meta\" id=\"no-reports\">No report has been made yet. The first is made after the first midnight (UTC) this hub runs through.</p>".into();
    }
    let rows: String = reports
        .iter()
        .map(|kept| {
            let state = match kept.state.as_str() {
                "sent" => format!(
                    "sent {}",
                    kept.tried_at.map(crate::ui::web::utc).unwrap_or_default()
                ),
                "too_old" => "never sent: too old".into(),
                _ if kept.tries > 0 => format!(
                    "waiting: tried {} times, last answer {}",
                    kept.tries,
                    kept.answer.as_deref().unwrap_or("none")
                ),
                _ => "waiting".into(),
            };
            format!(
                "<li id=\"report-{day}\"><strong>{day}</strong> <span class=\"meta\">{state}{to}</span>\
<details><summary>What {verb}</summary><pre>{body}</pre></details></li>",
                day = escape(&kept.day),
                state = escape(&state),
                to = kept
                    .endpoint
                    .as_deref()
                    .map(|endpoint| format!(" to {}", escape(endpoint)))
                    .unwrap_or_default(),
                verb = if kept.state == "sent" { "was sent" } else { "is kept" },
                body = escape(&pretty(&kept.body)),
            )
        })
        .collect();
    format!("<ul class=\"rows\" id=\"reports\">{rows}</ul>")
}

fn counted(title: &str, counts: &BTreeMap<String, u64>) -> String {
    let rows: String = counts
        .iter()
        .map(|(key, count)| format!("<tr><td>{}</td><td>{count}</td></tr>", escape(key)))
        .collect();
    format!(
        "<h3>{}</h3><table><tbody>{rows}</tbody></table>",
        escape(title)
    )
}

fn received(totals: &http::Totals) -> String {
    let tools: BTreeMap<String, u64> = totals
        .tools
        .iter()
        .map(|(tool, (calls, not_ok))| (format!("{tool} ({not_ok} not ok)"), *calls))
        .collect();
    format!(
        "<section class=\"card\" id=\"received\"><h2>Reports received, last 30 days</h2>\
<p class=\"meta\">{} reports: one per hub and day.</p>{}{}{}{}{}{}{}{}</section>",
        totals.reports,
        counted("Hubs per day", &totals.by_day),
        counted("Editions", &totals.editions),
        counted("Builds", &totals.builds),
        counted("Hubs' platforms", &totals.hub_platforms),
        counted("Machines' platforms", &totals.machines),
        counted("AI clients (calls)", &totals.clients),
        counted("Plugin versions (calls)", &totals.plugins),
        counted("Tools (calls)", &tools),
    )
}

/// `?reset=1` after the install's id was replaced.
#[derive(serde::Deserialize)]
pub(crate) struct Shown {
    reset: Option<String>,
}

/// This install's id, what it is, and its reset behind a confirm step: the `<details>` opens the
/// step, its button does it. No browser dialog.
fn install_card(id: &str, reset: bool) -> String {
    let done = if reset {
        "<p class=\"note\" id=\"install-reset\">A new install id was made. Reports made from now on carry it; the ones already made keep theirs.</p>"
    } else {
        ""
    };
    format!(
        "<section class=\"card\" id=\"install\"><h2>This install's id</h2><p><code id=\"install-id\">{id}</code></p>\
<p class=\"meta\" id=\"install-says\">{says}</p>{done}\
<details id=\"install-reset-step\"><summary>Make a new install id</summary>\
<p>The next report, and every signal from now on, carries a new random id; the project then counts this hub as a new install. Reports already made, sent or waiting, keep this one.</p>\
<form method=\"post\" action=\"/admin/telemetry/install/reset\"><p class=\"actions\"><button type=\"submit\">Yes, make a new id</button></p></form></details></section>",
        id = escape(id),
        says = escape(model::INSTALL_ID_SAYS),
    )
}

/// `POST /admin/telemetry/install/reset`: the confirm step's button. The owner's, from this
/// hub's own page only; back to the page, which says it was done.
async fn reset(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let person = match owner(&state, &headers).await {
        Ok(person) => person,
        Err(response) => return response,
    };
    if !crate::agenticff::web::approvals::same_origin(&headers, &state.hub.config) {
        return pages::message(
            StatusCode::FORBIDDEN,
            "Not changed",
            "Change this from the hub's own telemetry page.",
            Some(("/admin/telemetry", "Telemetry")),
        );
    }
    let now = crate::engine::system::now_secs();
    match super::service::reset_install(&state.hub.audit, &person.id, "web", now).await {
        Ok(_) => crate::ui::web::routes::see_other("/admin/telemetry?reset=1#install", &[]),
        Err(error) => {
            tracing::error!(target: "hub", code = %error.code, "telemetry: the install id was not replaced: {}", error.message);
            unavailable()
        }
    }
}

async fn page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(shown): Query<Shown>,
) -> Response {
    if let Err(response) = owner(&state, &headers).await {
        return response;
    }
    let config = &state.hub.config;
    let now = crate::engine::system::now_secs();
    let status = super::status(config);
    let read = async {
        let started = store::started_at(state.hub.audit.store(), now).await?;
        let install = store::install_id(state.hub.audit.store(), now).await?;
        let reports = store::reports(state.hub.audit.store()).await?;
        let preview = so_far(&state, now).await?;
        let totals = if config.telemetry.receive {
            let from = day_of(now.saturating_sub(30 * super::DAY));
            Some(http::totals(
                &store::received(state.hub.audit.store(), &from).await?,
            ))
        } else {
            None
        };
        devagotchi_contracts::BridgeResult::Ok((started, install, reports, preview, totals))
    }
    .await;
    let (started, install, reports, preview, totals) = match read {
        Ok(read) => read,
        Err(error) => {
            tracing::error!(target: "hub", "telemetry page: {}", error.message);
            return unavailable();
        }
    };
    let first_send = started + FIRST_SEND_AFTER;
    let when = match status {
        Status::On if now < first_send => format!(
            "<p class=\"note\" id=\"first-send\">Nothing is sent before {}: a day after this hub first started, so you can read the first report before it leaves.</p>",
            escape(&crate::ui::web::utc(first_send))
        ),
        _ => String::new(),
    };
    let preview = serde_json::to_string_pretty(&preview).unwrap_or_default();
    let body = format!(
        "<h1>Telemetry</h1><p id=\"status\">Telemetry is <strong>{status}</strong>. Reports go to <code>{endpoint}</code>.</p>\
<p class=\"note help\" id=\"why\">{why}</p><p class=\"meta\" id=\"how-off\">{how_off}</p>{when}{install}\
<section class=\"card\" id=\"now\"><h2>Today's report so far</h2><p class=\"meta\">Exactly what would be sent for today if the day ended now, but for its id, which is made at random when the report is made.</p><pre>{preview}</pre></section>\
<section class=\"card\" id=\"made\"><h2>Every report</h2>{reports}</section>{received}",
        status = escape(&status.words()),
        endpoint = escape(&super::endpoint(config).unwrap_or_else(|| "nowhere".into())),
        why = escape(&super::why(config.site().name())),
        how_off = escape(HOW_OFF),
        install = install_card(&install, shown.reset.is_some()),
        preview = escape(&preview),
        reports = reports_table(&reports),
        received = totals.as_ref().map(received).unwrap_or_default(),
    );
    pages::app_page(StatusCode::OK, "Telemetry", &body, Tab::Me)
}
