//! Mail's types and rules, no IO: a message the hub sends, what came of it, why one was refused
//! (the kind a person can act on, said in words), what each send was for, the one trait every way
//! of sending implements, and the shapes Cloud Admin › Settings › Email reads and sends.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use devagotchi_providers::ProviderEntry;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ops::providers::model::SecretHint;

/// Cloud Admin › Settings › Email.
pub const EMAIL_PATH: &str = "/cloud/settings/email";
/// How long one send or check may take, from the first byte to the last answer.
pub const DEADLINE: std::time::Duration = std::time::Duration::from_secs(20);
/// The sends a person sees on the page, newest first.
pub const SHOWN: usize = 20;
/// The sends kept; older ones are forgotten as new ones are kept.
pub const KEPT: i64 = 500;
/// A sender's address, and a recipient's, at most (RFC 5321 §4.5.3.1.3 with its brackets).
pub const ADDRESS_MAX: usize = 254;

/// An address in `Name <address>` or bare, checked: one address, no spaces or controls, a dot in
/// its domain (or `localhost`, a test's).
pub fn address_of(text: &str) -> Option<String> {
    let address = match (text.rfind('<'), text.rfind('>')) {
        (Some(open), Some(close)) if open < close => &text[open + 1..close],
        _ => text,
    }
    .trim();
    let ok = address.len() <= ADDRESS_MAX
        && address.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && !domain.is_empty()
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && (domain.contains('.') || domain == "localhost")
        })
        && address.matches('@').count() == 1
        && !address
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "<>,;\"()[]\\".contains(c));
    ok.then(|| address.to_string())
}

/// `mail.from`'s check: one address, or `Name <address>`.
pub fn check_sender(text: &str) -> Result<(), String> {
    Sender::parse(text)
        .map(|_| ())
        .map_err(|why| why.to_string())
}

/// The display name in `Name <address>`, when it has one.
pub fn name_of(text: &str) -> Option<String> {
    let open = text.rfind('<')?;
    let name = text[..open].trim().trim_matches('"').trim();
    (!name.is_empty() && !name.chars().any(char::is_control)).then(|| name.to_string())
}

/// The domain mail from `from` is sent as: what its SPF, DKIM and DMARC are about.
pub fn domain_of(from: &str) -> Option<String> {
    address_of(from)?
        .rsplit_once('@')
        .map(|(_, domain)| domain.to_ascii_lowercase())
}

/// An address as the send log keeps it: its first letter and its domain (`a…@example.com`),
/// so the operator sees where mail went without the log holding anyone's address.
pub fn masked(address: &str) -> String {
    match address.rsplit_once('@') {
        Some((local, domain)) => {
            let first: String = local.chars().take(1).collect();
            format!("{first}…@{}", domain.to_ascii_lowercase())
        }
        None => "…".into(),
    }
}

/// The sender as a message carries it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sender {
    pub name: Option<String>,
    pub address: String,
}

impl Sender {
    /// `Name <address>` or an address; else why not, for a person.
    pub fn parse(text: &str) -> Result<Self, String> {
        let address = address_of(text)
            .ok_or("The address mail is sent as is one address, or Name <address>.")?;
        Ok(Self {
            name: name_of(text),
            address,
        })
    }

    pub fn domain(&self) -> &str {
        self.address
            .rsplit_once('@')
            .map_or("", |(_, domain)| domain)
    }

    /// As a `From` value an API takes: `Name <address>`, the name quoted when it holds what a
    /// header's phrase may not (RFC 5322 §3.2.3), or the bare address.
    pub fn header(&self) -> String {
        match &self.name {
            None => self.address.clone(),
            Some(name) if name.chars().any(|c| "()<>[]:;@\\,.\"".contains(c)) => format!(
                "\"{}\" <{}>",
                name.replace('\\', "\\\\").replace('"', "\\\""),
                self.address
            ),
            Some(name) => format!("{name} <{}>", self.address),
        }
    }
}

/// The most recipients one message takes: the smallest bound among the senders (Resend's and
/// Postmark's 50).
pub const MAX_RECIPIENTS: usize = 50;

/// One message the hub sends: its recipients (the hub's own mail has one), a plain-text body,
/// and an HTML one when the sender gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outgoing {
    pub from: Sender,
    pub to: Vec<String>,
    pub subject: String,
    pub text: String,
    pub html: Option<String>,
    /// Where a reply goes, when it is not the sender.
    pub reply_to: Option<String>,
}

impl Outgoing {
    /// A plain-text message to one recipient, its parts checked.
    pub fn plain(from: &Sender, to: &str, subject: &str, text: &str) -> Result<Self, MailError> {
        Self::new(from, &[to.to_string()], subject, text, None)
    }

    /// A message, its parts checked: 1 to [`MAX_RECIPIENTS`] recipients, each one address; the
    /// subject one line.
    pub fn new(
        from: &Sender,
        to: &[String],
        subject: &str,
        text: &str,
        html: Option<&str>,
    ) -> Result<Self, MailError> {
        if to.is_empty() || to.len() > MAX_RECIPIENTS {
            return Err(MailError::new(
                Failure::Invalid,
                format!("A message goes to 1 to {MAX_RECIPIENTS} recipients."),
            ));
        }
        let to = to
            .iter()
            .map(|to| {
                address_of(to).ok_or_else(|| {
                    MailError::new(Failure::Invalid, "A recipient is not one email address.")
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            from: from.clone(),
            to,
            subject: subject.chars().filter(|c| !c.is_control()).collect(),
            text: text.to_string(),
            html: html.map(str::to_string),
            reply_to: None,
        })
    }

    /// `words` with every recipient's address taken out, so a refusal names no one.
    pub fn unnamed(&self, words: &str) -> String {
        self.to.iter().fold(words.to_string(), |words, to| {
            words.replace(to, "the recipient")
        })
    }
}

/// What came of a send: the provider's id for the message, when it gave one.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sent {
    pub id: Option<String>,
}

/// Why mail did not go, as a kind a person can act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    /// The server or the API refused the login, the key or what it may do.
    AuthRefused,
    /// TLS could not be set up: the server offers none, or its certificate is not trusted.
    TlsFailed,
    /// The server will not pass mail on to that recipient for this login.
    RelayDenied,
    /// The recipient's mailbox refused it, or does not exist.
    MailboxRefused,
    /// The address mail is sent as is refused: not verified, not this account's domain.
    SenderRefused,
    /// The provider is limiting how much is sent; it went on refusing after the tries.
    RateLimited,
    /// The provider took the message's request but refused it, or failed on its side.
    Rejected,
    /// The server or the API could not be reached.
    Unreachable,
    /// It did not answer within the deadline.
    TimedOut,
    /// The message itself is not one: a recipient that is not an address.
    Invalid,
    /// No way of sending mail is set up.
    NotSetUp,
}

impl Failure {
    pub fn code(self) -> &'static str {
        match self {
            Failure::AuthRefused => "auth_refused",
            Failure::TlsFailed => "tls_failed",
            Failure::RelayDenied => "relay_denied",
            Failure::MailboxRefused => "mailbox_refused",
            Failure::SenderRefused => "sender_refused",
            Failure::RateLimited => "rate_limited",
            Failure::Rejected => "rejected",
            Failure::Unreachable => "unreachable",
            Failure::TimedOut => "timed_out",
            Failure::Invalid => "invalid",
            Failure::NotSetUp => "not_set_up",
        }
    }

    pub fn parse(code: &str) -> Option<Failure> {
        [
            Failure::AuthRefused,
            Failure::TlsFailed,
            Failure::RelayDenied,
            Failure::MailboxRefused,
            Failure::SenderRefused,
            Failure::RateLimited,
            Failure::Rejected,
            Failure::Unreachable,
            Failure::TimedOut,
            Failure::Invalid,
            Failure::NotSetUp,
        ]
        .into_iter()
        .find(|failure| failure.code() == code)
    }
}

/// A send or a check refused: its kind, and the words for the operator (the provider's own,
/// scrubbed of every secret and of the recipient's address, with what to do next).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailError {
    pub failure: Failure,
    pub message: String,
}

impl MailError {
    pub fn new(failure: Failure, message: impl Into<String>) -> Self {
        Self {
            failure,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for MailError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// What an adapter's call comes to, later.
pub type Pending<'a, T> = Pin<Box<dyn Future<Output = Result<T, MailError>> + Send + 'a>>;

/// A way of sending mail, as one set of credentials reaches it: a mail server over SMTP, or a
/// vendor's HTTP API. Nothing in one knows whose mail it is or what it is for.
pub trait Adapter: Send + Sync {
    /// Send one message.
    fn send<'a>(&'a self, message: &'a Outgoing) -> Pending<'a, Sent>;
    /// Prove the credentials without sending anything: an SMTP server's TLS and login. An API's
    /// key is proven by its catalog entry's check when it is connected (`providers::check`), so
    /// an API adapter has nothing more to do here. `from` is the address mail will be sent as.
    fn check<'a>(&'a self, from: &'a Sender) -> Pending<'a, ()> {
        let _ = from;
        Box::pin(async { Ok(()) })
    }
    /// How it reaches the provider, for a person (`smtp.example.com:587, STARTTLS`): never a
    /// credential.
    fn describe(&self) -> String;
}

/// What a send was for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    /// A sign-in link (`/auth/email`).
    SignInLink,
    /// A password reset link (`/reset`).
    PasswordReset,
    /// A fresh claim link to the install's owner.
    ClaimLink,
    /// Something that waits for the person (an approval, a question).
    Ask,
    /// A space let in from early access.
    Admitted,
    /// An invite sent to a person from Cloud Admin.
    Invite,
    /// A test the operator sent from Settings › Email or the server's command line.
    Test,
    /// A visitor's request on the site's Talk to an expert page, to the hub's owner address.
    ExpertRequest,
    /// Staff's answer to such a request, to the visitor.
    ExpertReply,
}

impl Purpose {
    pub fn code(self) -> &'static str {
        match self {
            Purpose::SignInLink => "sign_in_link",
            Purpose::PasswordReset => "password_reset",
            Purpose::ClaimLink => "claim_link",
            Purpose::Ask => "ask",
            Purpose::Admitted => "admitted",
            Purpose::Invite => "invite",
            Purpose::Test => "test",
            Purpose::ExpertRequest => "expert_request",
            Purpose::ExpertReply => "expert_reply",
        }
    }

    pub fn parse(code: &str) -> Option<Purpose> {
        [
            Purpose::SignInLink,
            Purpose::PasswordReset,
            Purpose::ClaimLink,
            Purpose::Ask,
            Purpose::Admitted,
            Purpose::Invite,
            Purpose::Test,
            Purpose::ExpertRequest,
            Purpose::ExpertReply,
        ]
        .into_iter()
        .find(|purpose| purpose.code() == code)
    }
}

/// Where the mail in use was set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum MailSource {
    /// The email provider in use: Settings › Email, or Settings › Providers.
    Provider,
    /// The install's mail server (`auth.email` in the hub's config, from its `.env`): used only
    /// while no provider is.
    Install,
}

/// The way mail goes out now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MailInUse {
    pub source: MailSource,
    /// The catalog entry's id (`postmark`, `smtp`); `smtp` for the install's server.
    pub provider: String,
    pub provider_name: String,
    /// The connected account's id and label; none for the install's.
    pub account: Option<String>,
    pub label: String,
    /// How it is reached, in words: a server, its port and security, or the vendor's API.
    pub summary: String,
    /// The fields that are not secret, as given.
    pub settings: BTreeMap<String, String>,
    /// Each secret as a hint only.
    pub secrets: Vec<SecretHint>,
}

/// One send, as the log keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MailSendRow {
    /// Unix seconds.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub at: u64,
    pub purpose: Purpose,
    /// The provider's name it went through.
    pub provider: String,
    /// The recipient, masked: its first letter and its domain.
    pub to: String,
    pub ok: bool,
    pub failure: Option<Failure>,
    /// Why it was refused, in the provider's words, scrubbed.
    pub message: Option<String>,
}

/// `notify_mail_get`: what Settings › Email shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MailAnswer {
    /// Whether this person may change it (`settings:manage`).
    pub can_change: bool,
    pub in_use: Option<MailInUse>,
    /// The address mail is sent as (`Name <address>`); empty until it is set.
    pub from: String,
    /// The email catalog: every provider and custom SMTP, with its fields, links and records.
    pub providers: Vec<ProviderEntry>,
    /// The last sends, newest first.
    pub sends: Vec<MailSendRow>,
    /// Sends in the last 24 hours, and how many of them failed.
    pub sent_today: u32,
    pub failed_today: u32,
}

/// `notify_mail_save`: send through this provider (or custom SMTP) with these fields, as this
/// address. Its credentials are proven before anything is kept.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct MailSave {
    /// The email catalog entry's id.
    pub provider: String,
    /// Its fields, by the entry's ids. A secret is typed only on the operator's page.
    #[schemars(extend("x-field-class" = "secret"))]
    pub credentials: BTreeMap<String, String>,
    /// The address mail is sent as: an address, or `Name <address>`.
    pub from: String,
}

/// What a save did: the provider's verdict on the credentials, and the page as it is now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MailSaved {
    pub message: String,
    pub answer: MailAnswer,
}

/// `notify_mail_test`: one test message to this address, through the mail in use.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct MailTest {
    pub to: String,
}

/// What came of a test: sent, or why not; and the send as the log keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct MailTested {
    pub ok: bool,
    pub message: String,
    pub send: MailSendRow,
}
