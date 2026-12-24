//! The requests' types: what a visitor sends from the site's Talk to an expert page ([`Ask`], the
//! form as posted), and the wire types of Cloud Admin › Requests (`.ai/engine/patterns/api.md`),
//! where staff read and answer them. The types the UI reads derive `specta::Type` under the
//! crate's `typescript` feature (`devtool/api-codegen`). Then the site's words for the page and its
//! emails ([`ExpertCopy`], `messages.json` `expert`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where a visitor asks: the site's page, and where its form posts.
pub const PAGE_PATH: &str = "/expert";
/// Cloud Admin's page where staff read and answer the requests.
pub const ADMIN_PATH: &str = "/cloud/requests/expert";

/// The longest a visitor's name, company and words may be, in characters (as the table checks).
pub const NAME_MAX: usize = 120;
pub const COMPANY_MAX: usize = 120;
pub const BUILDS_MAX: usize = 300;
pub const MESSAGE_MAX: usize = 4000;
/// The longest answer staff write.
pub const REPLY_MAX: usize = 4000;

/// What kind of help a visitor asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum RequestKind {
    /// Help getting started: an account, an AI app, a first machine.
    Setup,
    /// A hub the service runs for them.
    Managed,
    /// Help running the product on their own server.
    OwnServer,
    /// Anything else.
    Question,
}

impl RequestKind {
    /// Every kind, in the order the page offers them.
    pub const ALL: [RequestKind; 4] = [
        RequestKind::Setup,
        RequestKind::Managed,
        RequestKind::OwnServer,
        RequestKind::Question,
    ];

    /// Its name in the store and in the form.
    pub fn as_str(self) -> &'static str {
        match self {
            RequestKind::Setup => "setup",
            RequestKind::Managed => "managed",
            RequestKind::OwnServer => "own_server",
            RequestKind::Question => "question",
        }
    }

    pub fn parse(text: &str) -> Option<RequestKind> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == text)
    }
}

/// Where a request stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum RequestStatus {
    /// Nobody on staff has answered it yet.
    New,
    /// Staff answered it (their words are kept, and say whether they went by email).
    Answered,
    /// Staff closed it without an answer: spam, a duplicate, nothing to do.
    Closed,
}

impl RequestStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            RequestStatus::New => "new",
            RequestStatus::Answered => "answered",
            RequestStatus::Closed => "closed",
        }
    }

    pub fn parse(text: &str) -> Option<RequestStatus> {
        [
            RequestStatus::New,
            RequestStatus::Answered,
            RequestStatus::Closed,
        ]
        .into_iter()
        .find(|status| status.as_str() == text)
    }
}

/// The page's form as a browser posts it. `leave_empty` is the field a person never sees (a
/// program that fills every field fills it too).
// Deliberately not `Debug`: nothing prints a visitor's words.
#[derive(Clone, Default, Deserialize)]
pub struct Ask {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub builds: String,
    #[serde(default)]
    pub leave_empty: String,
}

/// One request, as staff read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ExpertRequest {
    pub id: String,
    pub kind: RequestKind,
    pub name: String,
    pub email: String,
    pub company: Option<String>,
    /// How they build today, in their words.
    pub builds: Option<String>,
    pub message: String,
    pub status: RequestStatus,
    /// When they asked, in Unix seconds.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub asked_at: u64,
    /// Who on staff answered or closed it, by name, and when.
    pub answered_by: Option<String>,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub answered_at: Option<u64>,
    /// What staff answered.
    pub reply: Option<String>,
    /// The answer went to the visitor by email.
    pub mailed: bool,
}

/// `GET /api/v1/feedback/requests`: every request kept, newest first, and what the reader may do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct RequestsAnswer {
    pub requests: Vec<ExpertRequest>,
    /// Whether the reader answers and closes them (`requests:answer`).
    pub can_answer: bool,
    /// Whether the hub sends mail now: a new request is emailed to its owner address, and an
    /// answer can go to the visitor by email.
    pub mail: bool,
    /// Whether a new request is emailed to the hub's owner address (mail, and an address set in
    /// Settings).
    pub notifies: bool,
}

/// `POST /api/v1/feedback/requests/answer`: staff's answer to request `id`, emailed to the visitor
/// when `mail` (the hub must send mail), else kept as what was answered elsewhere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct RequestAnswer {
    pub id: String,
    pub reply: String,
    pub mail: bool,
}

/// `POST /api/v1/feedback/requests/close`: request `id` closed without an answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct RequestClose {
    pub id: String,
}

/// What a change did, in the words the audit chain has, and every request as it now stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct RequestsChanged {
    pub recorded: String,
    pub answer: RequestsAnswer,
}

// ---------------------------------------------------------------- the site's words

// The words of the site's Talk to an expert page around its own Markdown (`content/expert.md`,
// `site/web/expert.rs`): the form, the kinds of help it offers, the answer after sending and each
// refusal; and the two emails a request leads to: the one to the hub's owner about it and staff's
// answer to the visitor. They are the site's (`messages.json` `expert`, `crate::site`).

/// One kind of help: its name on the form and what it means, in plain words (inline markup).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindCopy {
    pub label: String,
    pub text: String,
}

/// Every kind the form offers ([`RequestKind`]), by its key.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpertKinds {
    pub setup: KindCopy,
    pub managed: KindCopy,
    pub own_server: KindCopy,
    pub question: KindCopy,
}

impl ExpertKinds {
    /// The words of `kind`.
    pub fn of(&self, kind: RequestKind) -> &KindCopy {
        match kind {
            RequestKind::Setup => &self.setup,
            RequestKind::Managed => &self.managed,
            RequestKind::OwnServer => &self.own_server,
            RequestKind::Question => &self.question,
        }
    }
}

/// What the page says when the form is refused, by the refusal's code (plain text).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpertRefusals {
    pub invalid_kind: String,
    pub invalid_name: String,
    pub invalid_email: String,
    pub invalid_message: String,
    pub too_long: String,
    pub not_a_person: String,
    pub rate_limited: String,
    pub not_from_this_hub: String,
    pub unavailable: String,
}

impl ExpertRefusals {
    /// The words for the refusal `code`; a store that failed for any code it does not name.
    pub fn of(&self, code: &str) -> &str {
        match code {
            "invalid_kind" => &self.invalid_kind,
            "invalid_name" => &self.invalid_name,
            "invalid_email" => &self.invalid_email,
            "invalid_message" => &self.invalid_message,
            "too_long" => &self.too_long,
            "not_a_person" => &self.not_a_person,
            "rate_limited" => &self.rate_limited,
            "not_from_this_hub" => &self.not_from_this_hub,
            _ => &self.unavailable,
        }
    }
}

/// The page's words. Labels and refusals are plain text; `privacy`, `sent` and `sent_next` take
/// inline markup. The emails are plain text: `mail_*` with `{kind}`, `{name}`, `{email}`,
/// `{company}`, `{builds}`, `{message}` and `{link}` (where staff answer it), `reply_*` with
/// `{name}`, `{reply}` and `{message}`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpertCopy {
    pub form_title: String,
    pub kind: String,
    pub kinds: ExpertKinds,
    pub name: String,
    pub email: String,
    pub email_hint: String,
    pub message: String,
    pub message_hint: String,
    pub company: String,
    pub builds: String,
    pub builds_hint: String,
    /// Beside the label of a field one may leave empty.
    pub optional: String,
    /// The label of the field people never see (it stays empty unless a program fills it).
    pub trap: String,
    pub submit: String,
    pub privacy: String,
    pub sent_title: String,
    pub sent: String,
    pub sent_next: String,
    pub refused_title: String,
    pub refusals: ExpertRefusals,
    pub mail_subject: String,
    pub mail_body: String,
    pub reply_subject: String,
    pub reply_body: String,
}

/// A template, what fills it, and whether it is inline markup.
type Check<'a> = (
    &'static str,
    &'a str,
    Vec<(&'static str, &'static str)>,
    bool,
);

impl ExpertCopy {
    /// Each template with what fills it where it is drawn or sent (`Site::check`).
    pub(crate) fn checks(&self) -> Vec<Check<'_>> {
        let mail = vec![
            ("kind", "Getting set up"),
            ("name", "Ada"),
            ("email", "ada@example.org"),
            ("company", "Example"),
            ("builds", "With Claude"),
            ("message", "Help me start."),
            ("link", "https://hub.example.org/cloud/requests/expert"),
        ];
        let reply = vec![
            ("name", "Ada"),
            ("reply", "Happy to help."),
            ("message", "Help me start."),
        ];
        let mut checks: Vec<Check<'_>> = vec![
            ("expert.privacy", &self.privacy, vec![], true),
            ("expert.sent", &self.sent, vec![], true),
            ("expert.sent_next", &self.sent_next, vec![], true),
            (
                "expert.mail_subject",
                &self.mail_subject,
                mail.clone(),
                false,
            ),
            ("expert.mail_body", &self.mail_body, mail, false),
            (
                "expert.reply_subject",
                &self.reply_subject,
                reply.clone(),
                false,
            ),
            ("expert.reply_body", &self.reply_body, reply, false),
        ];
        for kind in RequestKind::ALL {
            let words = self.kinds.of(kind);
            checks.push(("expert.kinds.label", &words.label, vec![], false));
            checks.push(("expert.kinds.text", &words.text, vec![], true));
        }
        for plain in [
            &self.form_title,
            &self.kind,
            &self.name,
            &self.email,
            &self.email_hint,
            &self.message,
            &self.message_hint,
            &self.company,
            &self.builds,
            &self.builds_hint,
            &self.optional,
            &self.trap,
            &self.submit,
            &self.sent_title,
            &self.refused_title,
        ] {
            checks.push(("expert", plain, vec![], false));
        }
        checks
    }
}
