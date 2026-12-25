//! The one owner of a request for input's decisions (G1): asking (a new request, and the
//! `needs_input` answer its AI gets), who may read and answer one and while when, what a
//! complete answer is, and what answering finishes, by the action that asked. The action's
//! MCP tool asks; the page (`super::http`) reads and answers.

use std::collections::{BTreeMap, BTreeSet};

use devagotchi_contracts::{BridgeError, BridgeResult, Need, NeedClass, NeedsInput};

use super::model::{InputRequest, PAGE_PATH, Question};
use super::store::{Answer, NewRequest, StoredNeed, StoredRequest};
use crate::clients::mcp::Hub;
use crate::engine::modules::model::Later;
use crate::engine::system::{now_secs, random};
use crate::identity::{Subject, accounts::Accounts};

/// How long a request waits for its person, in seconds; an answered one stays readable as
/// long again, for its AI to see.
pub const WAITS_SECS: u64 = 60 * 60;

/// A new request's id: `in_` and 128 random bits in hex. Not a credential: only the account
/// it was made for reads or answers it.
pub fn new_id(random: [u8; 16]) -> String {
    format!("in_{}", hex::encode(random))
}

/// An id as the hub makes them.
pub fn valid_id(id: &str) -> bool {
    id.strip_prefix("in_").is_some_and(|hex| {
        hex.len() == 32
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// The page on this hub (`public_url`) where the person answers request `id`.
pub fn page_url(public_url: &str, id: &str) -> String {
    format!(
        "{}{PAGE_PATH}?request={id}",
        public_url.trim_end_matches('/')
    )
}

/// Unix seconds as RFC 3339, UTC.
pub(crate) fn rfc3339(secs: u64) -> String {
    devagotchi_contracts::utc_rfc3339(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
}

/// What an action asks its person for: what a request keeps, but who asked and when.
pub struct Ask<'a> {
    /// The action, by its tool's name.
    pub action: &'a str,
    /// What answering does, in one line the page shows.
    pub summary: String,
    /// What is needed, in a sentence the AI can say to the person.
    pub message: String,
    /// What the AI gave, by field. Never a secret.
    pub given: BTreeMap<String, String>,
    pub needs: Vec<StoredNeed>,
}

fn not_yours() -> BridgeError {
    BridgeError::new(
        "input_not_yours",
        "No request with this id was made for this account.",
    )
}

/// The requests one store keeps.
pub struct Inputs<'a> {
    accounts: &'a Accounts,
}

impl<'a> Inputs<'a> {
    pub fn new(accounts: &'a Accounts) -> Self {
        Self { accounts }
    }

    /// Ask `subject`'s person for what `ask` needs: a request bound to `subject` in `tenant`,
    /// open for [`WAITS_SECS`], and the `needs_input` answer with the page on this hub.
    pub async fn ask(
        &self,
        subject: &Subject,
        tenant: &str,
        ask: Ask<'_>,
        public_url: &str,
    ) -> BridgeResult<NeedsInput> {
        let id = new_id(random());
        let now = now_secs();
        let request = NewRequest {
            id: &id,
            account: &subject.id,
            action: ask.action,
            summary: &ask.summary,
            given: &ask.given,
            needs: &ask.needs,
            asked_by: subject.client.as_deref(),
        };
        self.accounts
            .ask_input(tenant, &request, now, now + WAITS_SECS)
            .await?;
        Ok(NeedsInput::new(
            ask.message,
            needs(&ask.needs),
            page_url(public_url, &id),
            id,
        ))
    }

    /// Request `id`, when it was made for `subject`, whatever its state. Another account's
    /// request and no request at all are refused alike (`input_not_yours`), so nobody learns
    /// whether another's exists.
    pub async fn of(
        &self,
        subject: &Subject,
        tenant: &str,
        id: &str,
    ) -> BridgeResult<StoredRequest> {
        if !valid_id(id) {
            return Err(not_yours());
        }
        match self.accounts.input_request(tenant, id).await? {
            Some(request) if request.account == subject.id => Ok(request),
            _ => Err(not_yours()),
        }
    }

    /// Request `id` of `subject` while it takes an answer: refused once answered
    /// (`input_answered`) or past its time (`input_expired`).
    pub async fn open(
        &self,
        subject: &Subject,
        tenant: &str,
        id: &str,
        now: u64,
    ) -> BridgeResult<StoredRequest> {
        let request = self.of(subject, tenant, id).await?;
        if request.answer.is_some() {
            return Err(answered());
        }
        if request.expires_at <= now {
            return Err(expired());
        }
        Ok(request)
    }

    /// Mark `request` answered by `by` with what answering did; it stays readable for
    /// [`WAITS_SECS`] more. Refused when it was answered or ended meanwhile.
    pub async fn answer(
        &self,
        tenant: &str,
        request: &StoredRequest,
        by: &str,
        answer: &Answer,
    ) -> BridgeResult<()> {
        let now = now_secs();
        let kept = self
            .accounts
            .answer_input(tenant, &request.id, by, answer, now, now + WAITS_SECS)
            .await?;
        if kept { Ok(()) } else { Err(answered()) }
    }
}

pub(crate) fn answered() -> BridgeError {
    BridgeError::new("input_answered", "This request was answered already.")
}

pub(crate) fn expired() -> BridgeError {
    BridgeError::new(
        "input_expired",
        "This request ended without an answer; a new one is needed.",
    )
}

/// Each question as the contract's `needs` lists it.
pub(crate) fn needs(needs: &[StoredNeed]) -> Vec<Need> {
    needs
        .iter()
        .map(|need| Need {
            field: need.field.clone(),
            class: need.class,
            question: need.question.clone(),
            choices: (!need.choices.is_empty()).then(|| need.choices.clone()),
        })
        .collect()
}

/// What an AI gets each time it asks about a request still open: the same `needs_input`,
/// saying it still waits.
pub fn waiting(request: &StoredRequest, public_url: &str) -> NeedsInput {
    NeedsInput::new(
        format!(
            "Still waiting: {}. Give the person the link again if they lost it; ask again later.",
            request.summary
        ),
        needs(&request.needs),
        page_url(public_url, &request.id),
        request.id.clone(),
    )
}

/// The page's view of `request`, with the questions whose value is `kept` already.
pub fn view(request: &StoredRequest, kept: &BTreeSet<String>) -> InputRequest {
    InputRequest {
        id: request.id.clone(),
        action: request.action.clone(),
        summary: request.summary.clone(),
        asked_by: request.asked_by.clone(),
        questions: request
            .needs
            .iter()
            .map(|need| Question {
                field: need.field.clone(),
                class: need.class,
                question: need.question.clone(),
                choices: need.choices.clone(),
                hint: need.hint.clone(),
                link: need.link.clone(),
                kept: need.class == NeedClass::Secret && kept.contains(&need.field),
            })
            .collect(),
        expires_at: rfc3339(request.expires_at),
    }
}

/// Whether `answers` answer `request` whole: each `ask` answered (with one of its choices when
/// it has some), each `secret` answered unless one is `kept`, and nothing else. Refused with
/// the first question left (`input_missing`) or a field it does not ask (`invalid_request`).
/// No answer's value is in a refusal.
pub fn checked(
    request: &StoredRequest,
    answers: &BTreeMap<String, String>,
    kept: &BTreeSet<String>,
) -> BridgeResult<()> {
    if let Some(field) = answers
        .keys()
        .find(|field| !request.needs.iter().any(|need| &need.field == *field))
    {
        return Err(BridgeError::new(
            "invalid_request",
            format!("This request asks nothing called {field:?}."),
        ));
    }
    for need in &request.needs {
        let answer = answers.get(&need.field).map_or("", |answer| answer.trim());
        let missing = match need.class {
            NeedClass::Ask => {
                answer.is_empty()
                    || (!need.choices.is_empty() && !need.choices.iter().any(|c| c == answer))
            }
            NeedClass::Secret => answer.is_empty() && !kept.contains(&need.field),
        };
        if missing {
            return Err(BridgeError::new(
                "input_missing",
                format!("Answer this first: {}", need.question),
            ));
        }
    }
    Ok(())
}

/// The person's answers, by the field each was asked as.
pub(crate) type Answers = BTreeMap<String, String>;

/// An action that asks its person, as the domain that owns it declares it: how a request it made
/// is finished. A module lists its own (`Module::asks`), so nothing here names what is asked.
#[derive(Clone, Copy)]
pub(crate) struct Action {
    /// Its tool's name, as [`Ask::action`] gives it.
    pub name: &'static str,
    /// The secret questions whose value is kept already.
    pub kept: for<'a> fn(
        &'a Hub,
        &'a Subject,
        &'a str,
        &'a StoredRequest,
    ) -> Later<'a, BridgeResult<BTreeSet<String>>>,
    /// What the answers do: never a secret's value back.
    pub finish: for<'a> fn(
        &'a Hub,
        &'a Subject,
        &'a str,
        &'a StoredRequest,
        &'a Answers,
    ) -> Later<'a, BridgeResult<Answer>>,
    /// The audit line's place and target: the same its button and its tool write, so the action
    /// has one line whichever door finished it.
    pub line: fn(&StoredRequest) -> (String, String),
}

/// The action `name`, of a module or of a domain that is not one yet.
fn action(name: &str) -> Option<&'static Action> {
    crate::engine::modules::service::asks()
        .chain([&crate::machines::clis::service::INSTALL_ACTION])
        .find(|action| action.name == name)
}

fn unknown_action(action: &str) -> BridgeError {
    BridgeError::new(
        "invalid_request",
        format!("This hub no longer finishes {action:?}; ask your AI again."),
    )
}

/// The secret questions of `request` whose value is kept already, by the action's domain.
pub(crate) async fn kept(
    hub: &Hub,
    subject: &Subject,
    tenant: &str,
    request: &StoredRequest,
) -> BridgeResult<BTreeSet<String>> {
    let action = action(&request.action).ok_or_else(|| unknown_action(&request.action))?;
    (action.kept)(hub, subject, tenant, request).await
}

/// Finish `request` with the `answers` of its person, `subject`: what the action did, never a
/// secret's value. The action's own refusals pass through.
pub(crate) async fn finish(
    hub: &Hub,
    subject: &Subject,
    tenant: &str,
    request: &StoredRequest,
    answers: &Answers,
) -> BridgeResult<Answer> {
    let action = action(&request.action).ok_or_else(|| unknown_action(&request.action))?;
    (action.finish)(hub, subject, tenant, request, answers).await
}

/// The audit line's place and target for answering `request`.
pub(crate) fn line(request: &StoredRequest) -> (String, String) {
    match action(&request.action) {
        Some(action) => (action.line)(request),
        None => (String::new(), request.id.clone()),
    }
}
