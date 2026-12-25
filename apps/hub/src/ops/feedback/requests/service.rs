//! The one owner of what a request is and what may happen to it: a visitor's ask checked, held to
//! the hour's limits and kept; the list staff read; an answer (emailed to the visitor when asked)
//! or a close, once each. Every change is on the hub's audit chain (its home tenant's) in the
//! transaction that makes it, named by the request's id and kind, never by the visitor's words or
//! address. The email to the hub's owner about a new request is [`tell_owner`].

use std::net::IpAddr;
use std::sync::Arc;

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::{
    ADMIN_PATH, Ask, BUILDS_MAX, COMPANY_MAX, ExpertRequest, MESSAGE_MAX, NAME_MAX, REPLY_MAX,
    RequestKind, RequestStatus,
};
use super::store::{self, Row, Settled};
use crate::clients::notify::mail::{model::Purpose, service::Mail};
use crate::engine::config::HubConfig;
use crate::engine::store::{Failed, transaction};
use crate::identity::accounts::Accounts;
use crate::identity::accounts::email::normalize_email;
use crate::identity::accounts::tenants::{home_in, record_in};

/// Requests one network address may send in an hour.
pub const PER_SOURCE_PER_HOUR: i64 = 5;
/// Requests the page takes in an hour from everyone, so a flood from many addresses stops too.
pub const PER_HOUR: i64 = 100;
/// The most requests the list shows.
pub const LIST_MAX: u64 = 500;
/// How long a settled request is kept: a year after it was answered or closed.
pub const KEPT_SECS: i64 = 365 * 24 * 3600;

/// A visitor's ask, checked: what is kept.
pub struct Checked {
    pub kind: RequestKind,
    pub name: String,
    pub email: String,
    pub message: String,
    pub company: Option<String>,
    pub builds: Option<String>,
}

/// The requests of one hub: its accounts' store, its key and its chain.
#[derive(Clone)]
pub struct Requests {
    accounts: Arc<Accounts>,
}

fn refusal(code: &str, message: &str) -> BridgeError {
    BridgeError::new(code, message)
}

/// `text` trimmed, its control characters gone (a line break kept where `lines`); `None` when
/// nothing is left.
fn clean(text: &str, lines: bool) -> Option<String> {
    let kept: String = text
        .replace("\r\n", "\n")
        .chars()
        .filter(|c| !c.is_control() || (lines && (*c == '\n' || *c == '\t')))
        .collect();
    let kept = kept.trim();
    (!kept.is_empty()).then(|| kept.to_string())
}

/// `text`, at most `max` characters, or `too_long` naming `what`.
fn within(text: Option<String>, max: usize, what: &str) -> BridgeResult<Option<String>> {
    match text {
        Some(text) if text.chars().count() > max => Err(refusal(
            "too_long",
            &format!("{what} is longer than {max} characters."),
        )),
        text => Ok(text),
    }
}

/// The form as the page posted it, checked: a kind it offers, a name, an email address and the
/// words, each within its length, and the field no person sees left empty.
pub fn check(ask: &Ask) -> BridgeResult<Checked> {
    if !ask.leave_empty.is_empty() {
        return Err(refusal(
            "not_a_person",
            "A field people never see was filled in, as programs do. Nothing was sent.",
        ));
    }
    let kind = RequestKind::parse(ask.kind.trim())
        .ok_or_else(|| refusal("invalid_kind", "Choose what kind of help you would like."))?;
    let name = within(clean(&ask.name, false), NAME_MAX, "The name")?
        .ok_or_else(|| refusal("invalid_name", "Say what we should call you."))?;
    let email = normalize_email(&ask.email).ok_or_else(|| {
        refusal(
            "invalid_email",
            "That is not an email address we can answer.",
        )
    })?;
    let message = within(clean(&ask.message, true), MESSAGE_MAX, "The message")?
        .ok_or_else(|| refusal("invalid_message", "Say what you would like help with."))?;
    Ok(Checked {
        kind,
        name,
        email,
        message,
        company: within(clean(&ask.company, false), COMPANY_MAX, "The company")?,
        builds: within(clean(&ask.builds, false), BUILDS_MAX, "How you build")?,
    })
}

/// The change on the hub's audit chain (its home tenant's), in the transaction that makes it.
async fn audit(
    accounts: &Accounts,
    connection: &mut sqlx::AnyConnection,
    by: &str,
    event: &str,
    detail: &str,
    now: u64,
) -> Result<(), Failed> {
    let home = home_in(connection).await?;
    accounts.store().scope(connection, &home).await?;
    record_in(connection, &home, by, event, detail, now).await
}

fn secs(now: u64) -> i64 {
    i64::try_from(now).unwrap_or(i64::MAX)
}

fn unknown(id: &str) -> BridgeError {
    refusal(
        "request_not_found",
        &format!("There is no request {id}; read the list again."),
    )
}

fn settled_already() -> BridgeError {
    refusal(
        "already_settled",
        "Someone answered or closed this request already; read the list again.",
    )
}

impl Requests {
    pub fn new(accounts: Arc<Accounts>) -> Self {
        Self { accounts }
    }

    /// This hub's requests: on a hub with its own accounts.
    pub fn of(state: &crate::AppState) -> Option<Self> {
        state
            .passkeys
            .as_ref()
            .map(|hub| Self::new(hub.accounts().clone()))
    }

    /// Keep a visitor's request from `source` at `now`, within the hour's limits: its id.
    pub async fn ask(&self, ask: &Checked, source: IpAddr, now: u64) -> BridgeResult<String> {
        let id = format!("req_{}", hex::encode(crate::engine::system::random::<8>()));
        let source = hex::encode(
            &self
                .accounts
                .mac("expert source", source.to_string().as_bytes())[..16],
        );
        let new = Row {
            id: id.clone(),
            kind: ask.kind.as_str().into(),
            name: ask.name.clone(),
            email: ask.email.clone(),
            company: ask.company.clone(),
            builds: ask.builds.clone(),
            message: ask.message.clone(),
            status: RequestStatus::New.as_str().into(),
            asked_at: secs(now),
            answered_by: None,
            answered_at: None,
            reply: None,
            mailed: false,
        };
        let detail = format!("A visitor asked for {} help ({id})", ask.kind.as_str());
        let accounts = &self.accounts;
        transaction!(accounts.store(), |connection| {
            store::prune(connection, secs(now) - 3600, secs(now) - KEPT_SECS).await?;
            let (from_source, from_all) = store::counts(connection, &source).await?;
            if from_source >= PER_SOURCE_PER_HOUR || from_all >= PER_HOUR {
                return Err(refusal(
                    "rate_limited",
                    "Many requests were sent just now; try again in an hour.",
                )
                .into());
            }
            store::add(connection, &new, &source).await?;
            audit(
                accounts,
                connection,
                "site",
                "feedback.requested",
                &detail,
                now,
            )
            .await
        })?;
        Ok(id)
    }

    /// The newest requests, as staff read them: who answered each by their name.
    pub async fn list(&self) -> BridgeResult<Vec<ExpertRequest>> {
        let rows = transaction!(self.accounts.store(), |connection| {
            Ok(store::newest(connection, LIST_MAX).await?)
        })?;
        let mut shown = Vec::with_capacity(rows.len());
        for row in rows {
            let answered_by = match &row.answered_by {
                Some(id) => Some(match self.accounts.get(id).await? {
                    Some(account) if !account.name.is_empty() => account.name,
                    _ => id.clone(),
                }),
                None => None,
            };
            shown.push(view(row, answered_by)?);
        }
        Ok(shown)
    }

    /// The request `id`, unsettled: what an answer is written to.
    async fn open(&self, id: &str) -> BridgeResult<Row> {
        let found = transaction!(self.accounts.store(), |connection| {
            Ok(store::one(connection, id).await?)
        })?;
        let row = found.ok_or_else(|| unknown(id))?;
        if row.status != RequestStatus::New.as_str() {
            return Err(settled_already());
        }
        Ok(row)
    }

    /// Settle request `id` as `status`, by `by` at `now`: the words of what was done.
    async fn settle(&self, settled: Settled<'_>, kind: &str, now: u64) -> BridgeResult<String> {
        let (event, recorded) = match settled.status {
            "answered" if settled.mailed => (
                "feedback.answered",
                format!("Answered the request {} by email", settled.id),
            ),
            "answered" => (
                "feedback.answered",
                format!("Noted the answer to the request {}", settled.id),
            ),
            _ => (
                "feedback.closed",
                format!("Closed the request {}", settled.id),
            ),
        };
        let detail = format!("{recorded} ({kind} help)");
        let accounts = &self.accounts;
        transaction!(accounts.store(), |connection| {
            if !store::settle(connection, &settled).await? {
                return Err(settled_already().into());
            }
            audit(accounts, connection, settled.by, event, &detail, now).await
        })?;
        Ok(recorded)
    }

    /// Staff's answer `reply` to request `id`, by `by` at `now`; with `mail`, emailed to the
    /// visitor first (refused when the hub cannot send, and nothing is kept when it fails).
    pub async fn answer(
        &self,
        config: &HubConfig,
        mail: Option<&Mail>,
        by: &str,
        id: &str,
        reply: &str,
        now: u64,
    ) -> BridgeResult<String> {
        let reply = within(clean(reply, true), REPLY_MAX, "The answer")?
            .ok_or_else(|| refusal("invalid_reply", "Write the answer first."))?;
        let row = self.open(id).await?;
        let mailed = match mail {
            Some(mail) => {
                let site = config.site();
                let words = &site.messages.expert;
                let ctx = crate::site::Ctx::new(&site)
                    .with("name", row.name.clone())
                    .with("reply", reply.clone())
                    .with("message", row.message.clone());
                let subject = ctx.plain(&words.reply_subject);
                let body = ctx.plain(&words.reply_body);
                mail.send(Purpose::ExpertReply, &row.email, &subject, &body)
                    .await
                    .map_err(|error| {
                        refusal(
                            "mail_failed",
                            &format!("The answer was not emailed, and nothing was kept: {error}"),
                        )
                    })?;
                true
            }
            None => false,
        };
        let settled = Settled {
            id,
            status: RequestStatus::Answered.as_str(),
            by,
            at: secs(now),
            reply: Some(&reply),
            mailed,
        };
        self.settle(settled, &row.kind, now).await
    }

    /// Close request `id` without an answer, by `by` at `now`.
    pub async fn close(&self, by: &str, id: &str, now: u64) -> BridgeResult<String> {
        let row = self.open(id).await?;
        let settled = Settled {
            id,
            status: RequestStatus::Closed.as_str(),
            by,
            at: secs(now),
            reply: None,
            mailed: false,
        };
        self.settle(settled, &row.kind, now).await
    }
}

/// A kept row as staff read it.
fn view(row: Row, answered_by: Option<String>) -> BridgeResult<ExpertRequest> {
    let damaged = || refusal("request_damaged", "A kept request could not be read.");
    Ok(ExpertRequest {
        kind: RequestKind::parse(&row.kind).ok_or_else(damaged)?,
        status: RequestStatus::parse(&row.status).ok_or_else(damaged)?,
        id: row.id,
        name: row.name,
        email: row.email,
        company: row.company,
        builds: row.builds,
        message: row.message,
        asked_at: u64::try_from(row.asked_at).map_err(|_| damaged())?,
        answered_by,
        answered_at: row.answered_at.and_then(|at| u64::try_from(at).ok()),
        reply: row.reply,
        mailed: row.mailed,
    })
}

/// Whether a new request is emailed to the hub's owner: the hub sends mail and an owner address
/// is set (`identity.owner_email`, Cloud Admin › Settings).
pub fn notifies(config: &HubConfig, mail: Option<&Mail>) -> bool {
    mail.is_some_and(Mail::available) && !config.live().owner_email.trim().is_empty()
}

/// Email the hub's owner about the new request `id`, when [`notifies`]: the site's words with the
/// visitor's, and where staff answer it. A failure is logged: the request is kept either way.
pub async fn tell_owner(config: &HubConfig, mail: &Mail, ask: &Checked, id: &str) {
    if !notifies(config, Some(mail)) {
        return;
    }
    let site = config.site();
    let words = &site.messages.expert;
    let ctx = crate::site::Ctx::new(&site)
        .with("kind", words.kinds.of(ask.kind).label.clone())
        .with("name", ask.name.clone())
        .with("email", ask.email.clone())
        .with("company", ask.company.clone().unwrap_or_default())
        .with("builds", ask.builds.clone().unwrap_or_default())
        .with("message", ask.message.clone())
        .with(
            "link",
            format!("{}{ADMIN_PATH}", config.public_url.trim_end_matches('/')),
        );
    let to = config.live().owner_email;
    let (subject, body) = (ctx.plain(&words.mail_subject), ctx.plain(&words.mail_body));
    if let Err(why) = mail
        .send(Purpose::ExpertRequest, to.trim(), &subject, &body)
        .await
    {
        tracing::warn!(target: "hub", "the email about request {id} was not sent: {why}");
    }
}
