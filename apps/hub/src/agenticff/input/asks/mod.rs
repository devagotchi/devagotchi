//! Asks (launch L13): one list of everything waiting for a person, read from each kind's own
//! owner, never a second store. A machine joining (`machines::http::waiting_for`), an AI's access
//! request (`machines::access`), a root step (`machines::root_steps`), a board approval
//! (`agenticff::web::approvals::pending`) and an AI's request for input (`input::store`). Each
//! ask names its one page, where its owner decides it as before; every surface shows this list
//! and links there.

pub(crate) mod http;

use crate::AppState;
use crate::agenticff::input::model::{Ask, AskAnswer, AskKind, AsksAnswer};
use crate::identity::Subject;

/// Unix seconds from a time the store keeps in seconds or milliseconds.
fn seconds(at: i64) -> Option<u64> {
    let at = u64::try_from(at).ok()?;
    Some(if at > 100_000_000_000 { at / 1000 } else { at })
}

/// Everything waiting for `subject`, newest first. A kind that cannot be read is named in
/// `unread` and the rest still shown.
pub(crate) async fn of(state: &AppState, subject: &Subject) -> AsksAnswer {
    let mut asks = Vec::new();
    let mut unread = Vec::new();
    let now = crate::engine::system::now_secs();
    let tenant = subject.tenant.clone().unwrap_or_default();
    // A person acting as themselves: not an organisation's environment, an agent or a key.
    let person = subject.org.is_none() && subject.agent.is_none() && subject.via != "key";

    match crate::machines::http::waiting_for(state, subject).await {
        Ok(waiting) => asks.extend(waiting.waiting.into_iter().map(|machine| Ask {
            id: format!("join:{}", machine.name),
            kind: AskKind::Join,
            title: format!("{} asks to join", machine.name),
            detail: Some("Type the code it shows to let it in. It joins as yours.".to_string()),
            asked_by: None,
            machine: Some(machine.name),
            asked_at: None,
            expires_at: Some(machine.expires_at),
            page: http::ASKS_PAGE.to_string(),
            answer: AskAnswer::Code,
        })),
        Err(_) => unread.push(AskKind::Join),
    }

    if let Some(hub) = state.passkeys.as_ref() {
        if person {
            let access = crate::machines::access::Access::new(hub.accounts().clone());
            let query = crate::machines::access::AccessPageQuery {
                status: Some("pending".to_string()),
                ..Default::default()
            };
            match access
                .access_requests(
                    &subject.id,
                    &crate::agenticff::Actor::human(&subject.id),
                    &query,
                )
                .await
            {
                Ok(page) => asks.extend(page.rows.iter().filter_map(access_ask)),
                Err(_) => unread.push(AskKind::Access),
            }
        }
        if !tenant.is_empty() {
            let now_ms = now.saturating_mul(1000);
            match crate::machines::root_steps::store::waiting_of(
                &hub.accounts().store,
                &tenant,
                &subject.id,
                now_ms,
            )
            .await
            {
                Ok(steps) => asks.extend(steps.into_iter().map(|step| Ask {
                    id: format!("root_step:{}", step.id),
                    kind: AskKind::RootStep,
                    title: format!(
                        "{} asks to run as root on {}",
                        step.ask.client, step.ask.machine
                    ),
                    detail: Some(step.ask.command.clone()),
                    asked_by: Some(step.ask.client.clone()),
                    machine: Some(step.ask.machine.clone()),
                    asked_at: Some(step.asked_at / 1000),
                    expires_at: Some(
                        (step.asked_at + crate::machines::root_steps::model::WAITING_FOR_MS) / 1000,
                    ),
                    page: format!("{}/{}", crate::machines::root_steps::model::PAGE, step.id),
                    answer: AskAnswer::Page,
                })),
                Err(_) => unread.push(AskKind::RootStep),
            }
            match hub.accounts().open_inputs(&tenant, &subject.id, now).await {
                Ok(requests) => asks.extend(requests.into_iter().map(|request| Ask {
                    id: format!("input:{}", request.id),
                    kind: AskKind::Input,
                    title: request.summary.clone(),
                    detail: Some(format!("For {}", request.action)),
                    asked_by: request.asked_by.clone(),
                    machine: None,
                    asked_at: Some(request.created_at),
                    expires_at: Some(request.expires_at),
                    page: crate::agenticff::input::service::page_url("", &request.id),
                    answer: AskAnswer::Page,
                })),
                Err(_) => unread.push(AskKind::Input),
            }
        }
    }

    if state.hub.may_approve(subject) {
        match crate::agenticff::web::approvals::pending(state, subject).await {
            Ok(pending) => asks.extend(pending.into_iter().map(|(project, approval)| Ask {
                id: format!("approval:{project}:{}", approval.id),
                kind: AskKind::Approval,
                title: approval.title.clone(),
                detail: Some(approval.description.clone()).filter(|text| !text.is_empty()),
                asked_by: Some(approval.requested_by.clone()),
                machine: approval.target.clone(),
                asked_at: seconds(approval.requested_at),
                expires_at: None,
                page: crate::agenticff::model::approval_page(&project, &approval.id),
                answer: AskAnswer::Page,
            })),
            Err(_) => unread.push(AskKind::Approval),
        }
    }

    asks.sort_by(|a, b| b.asked_at.unwrap_or(now).cmp(&a.asked_at.unwrap_or(now)));
    AsksAnswer { asks, unread }
}

/// A pending access request row (`machines::access::reads`) as an ask.
fn access_ask(row: &serde_json::Value) -> Option<Ask> {
    let id = row.get("id")?.as_str()?.to_string();
    let text = |key: &str| {
        row.get(key)
            .and_then(|value| value.as_str())
            .map(str::to_string)
    };
    let machine = text("machine");
    let principal = text("principal");
    let title = match (&principal, &machine) {
        (Some(principal), Some(machine)) => format!("{principal} asks for access to {machine}"),
        (None, Some(machine)) => format!("Access to {machine} is asked for"),
        _ => "Machine access is asked for".to_string(),
    };
    Some(Ask {
        page: format!("/app/access/requests/{id}"),
        id: format!("access:{id}"),
        kind: AskKind::Access,
        title,
        detail: text("reason").or_else(|| text("task")),
        asked_by: principal,
        machine,
        asked_at: row
            .get("created_at")
            .and_then(|value| value.as_i64())
            .and_then(seconds),
        expires_at: row
            .get("expires_at")
            .and_then(|value| value.as_i64())
            .and_then(seconds),
        answer: AskAnswer::Page,
    })
}

#[cfg(test)]
mod tests;
