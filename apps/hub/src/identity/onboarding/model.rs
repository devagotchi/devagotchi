//! The first accounts' wire types (`.ai/patterns/api.md`; ADR 0020, POA&M 87): the claim page (the
//! built-in account's password, then the master account), the sign-up page (every account, an
//! invite code), the welcome page of a customer staff added (POA&M 325), the built-in account as
//! Cloud Admin shows it, and the one-time offer to make the same login on the suite's other
//! products. They derive `specta::Type` under the crate's `typescript` feature, so the UI's
//! `identity` client is generated from them. No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::commercial::tenancy::invites::address::model::SpaceAddress;
use crate::identity::accounts::signup::model::AgeBand;
use crate::identity::profile::fields::model::FieldAsks;

/// The claim page (`apps/web/src/routes/(access)/claim/`) and the sign-up page (`apps/web/src/routes/(access)/signup/`).
pub const CLAIM_PATH: &str = "/claim";
pub const SIGN_UP_PATH: &str = "/signup";
/// The reset page (`apps/web/src/routes/(access)/reset/`).
pub const RESET_PATH: &str = "/reset";
/// The welcome page (`apps/web/src/routes/(access)/join/`), where a customer staff added sets their password
/// (POA&M 325); their welcome link opens it, its token after `#`.
pub const JOIN_PATH: &str = "/join";
/// Where the claim lands once the owner's account is made: Cloud Admin's setup guide, the
/// operations panel, never a customer's dashboard (ADR 0020, amended 2026-12-25).
pub const CLAIMED_PATH: &str = "/cloud/overview/setup";

/// What a person attests about their age, as the forms ask it: never a date of birth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum AgeAnswer {
    EighteenOrOlder,
    SixteenOrSeventeen,
    UnderSixteen,
}

impl AgeAnswer {
    pub fn band(self) -> AgeBand {
        match self {
            AgeAnswer::EighteenOrOlder => AgeBand::EighteenOrOlder,
            AgeAnswer::SixteenOrSeventeen => AgeBand::SixteenOrSeventeen,
            AgeAnswer::UnderSixteen => AgeBand::UnderSixteen,
        }
    }
}

/// Where the claim stands for the browser asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum ClaimState {
    /// Nobody has claimed it: the code and the built-in account's password come next.
    Open,
    /// This browser is signed in as the built-in account and the hub has no master account yet:
    /// the person's own account comes next.
    Master,
    /// It is claimed: sign in.
    Done,
    /// Its config names its owner: it is never claimed in a browser.
    NotHere,
}

/// `GET /api/v1/identity/claim`: where the claim stands, and the shortest password it takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ClaimAnswer {
    pub state: ClaimState,
    pub password_min: u32,
    /// The username the built-in account signs in with.
    pub builtin_username: String,
    /// Where the person goes once their account is made.
    pub next: String,
    /// While the hub is open to a claim: whether its claim page can email a fresh claim link to
    /// the install's owner address, and what it lacks if not. `None` in every other state.
    #[serde(default)]
    pub mail: Option<ClaimMail>,
    /// What the master account is asked: staff's rule (POA&M 325).
    pub fields: FieldAsks,
}

/// Whether a fresh claim link can be emailed (`identity_claim_mail`): it goes only to the address
/// the install named as its owner's (`identity.owner_email`), which no answer carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ClaimMail {
    /// The install named its owner's email address.
    pub owner_email: bool,
    /// The hub can send email: a mail server from its install, or the email provider in use.
    pub mail: bool,
    /// How long a mailed link works, in minutes.
    pub minutes: u32,
}

/// `POST /api/v1/identity/claim/mail`: the same answer whoever asks. A link is on its way to the
/// owner's address, live this long, beside every earlier link still live.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ClaimMailed {
    pub minutes: u32,
}

/// The variable an install names its owner's email address with (`install.sh --owner-email`,
/// written to `.env`): it pins the live setting `identity.owner_email` (Cloud Admin › Settings shows
/// it and leaves it).
pub const OWNER_EMAIL_ENV: &str = "DEVAGOTCHI_HUB_OWNER_EMAIL";

/// Whether `address` may be the owner's address: one plain email address, as a sign-in takes it.
/// The words say why not, for the settings page.
pub fn check_owner_email(address: &str) -> Result<(), String> {
    match crate::identity::accounts::email::normalize_email(address) {
        Some(_) => Ok(()),
        None => Err("one email address, such as you@example.com".into()),
    }
}

/// The owner's address [`OWNER_EMAIL_ENV`] names in `env`, as kept (lowercase); `None` when unset
/// or empty; why not when it is not one address, so a bad install stops the start.
pub fn owner_email_from(env: &dyn Fn(&str) -> Option<String>) -> Result<Option<String>, String> {
    let Some(typed) = env(OWNER_EMAIL_ENV).filter(|typed| !typed.trim().is_empty()) else {
        return Ok(None);
    };
    crate::identity::accounts::email::normalize_email(&typed)
        .map(Some)
        .ok_or_else(|| format!("{OWNER_EMAIL_ENV} is one email address, not {typed:?}"))
}

/// `POST /api/v1/identity/claim`: the code from the link, and the built-in account's password.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ClaimIn {
    pub code: String,
    pub password: String,
}

/// A person, as the sign-up form gives them: a username AND an email, both signing in with the
/// password; a first and a last name; an age attestation. A field the customer's rule does not ask
/// (`FieldAsks`, POA&M 325) is left out or empty, and one it asks as optional may be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct PersonIn {
    pub username: String,
    pub email: String,
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
    pub password: String,
    #[serde(default)]
    pub age: Option<AgeAnswer>,
}

/// The hub's owner, as the claim's second step gives them: what staff need and no customer field
/// (the operator, 2026-12-25: the ops side asks no age; ADR 0020, amended that day). A username
/// AND an email, both signing in with the password, and a first and a last name as staff's rule
/// asks them (`ClaimAnswer::fields`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct OperatorIn {
    pub username: String,
    pub email: String,
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
    pub password: String,
}

/// `POST /api/v1/identity/sign-up`: a person, and an invite code when they have one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct SignUpIn {
    pub person: PersonIn,
    #[serde(default)]
    pub invite: Option<String>,
    /// Where the browser goes on once signed in: the hub's own path an AI app's way back named
    /// (its authorize request), held to this hub's own paths; the hub's root when none.
    #[serde(default)]
    pub return_to: Option<String>,
}

/// An account just made: where its browser goes now (signed in), and whether it waits to be let in
/// (early access, no invite).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct AccountMade {
    pub username: String,
    pub waiting: bool,
    pub next: String,
    /// What became of the friendly address its invite proposed (POA&M 322); `None`: it proposed
    /// none, and the space has its random address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<SpaceAddress>,
}

/// `GET /api/v1/identity/sign-up`: whether this hub takes sign-ups, by which rule, and the age and
/// password it asks for on its default plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SignUpAnswer {
    /// `open`, `early_access`, `closed`; `none` on a hub with one owner, where nobody signs up.
    pub mode: String,
    pub password_min: u32,
    /// The age a sign-up asks for without an invite: 16 on a free plan, else 18.
    pub age: u8,
    /// Where an existing account signs in.
    pub sign_in: String,
    /// What a sign-up without an invite is asked: the customer's rule for the default plan.
    pub fields: FieldAsks,
}

/// `POST /api/v1/identity/sign-up/invite`: a code to check before the form is sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct InviteCheckIn {
    pub code: String,
}

/// What a code is: live or not (unknown, used up, expired and revoked read the same), the plan it
/// gives and the age that plan asks for, and an early-adopter grant's cohort when it gives one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InviteCheck {
    pub live: bool,
    pub plan_name: Option<String>,
    pub age: u8,
    /// What a sign-up with it is asked: the customer's rule for its plan (the default plan's when it
    /// is not live).
    pub fields: FieldAsks,
    pub cohort: Option<String>,
    /// What a live invite says to its person (POA&M 316), as the engine wrote it from its plan,
    /// grant and the site's words: what they receive, the team's note, its offers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receives: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offers: Option<Vec<String>>,
    /// The one address it was sent to, which alone may take it; told only to whoever holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Whether that address has an account here already, which takes it by signing in
    /// (`identity_invite_accept`), and whether the caller is signed in to that account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yours: Option<bool>,
    /// The friendly address it proposes for their space, whole (POA&M 322), and whether the space
    /// gets it if they accept now (nobody took it, and its plan still includes one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_free: Option<bool>,
}

/// `POST /api/v1/identity/sign-up/invite/accept`: an invite taken into the account signed in, its
/// plan, grant and offers on that account's own space; where the browser goes now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct InviteTaken {
    pub next: String,
    /// What became of the friendly address it proposed (POA&M 322).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<SpaceAddress>,
}

/// `GET /api/v1/identity/builtin`: the built-in account as Cloud Admin shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct BuiltinAnswer {
    pub exists: bool,
    pub username: String,
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub created_at: Option<u64>,
    /// Its last sign-ins, newest first (seconds).
    #[cfg_attr(feature = "typescript", specta(type = Vec<specta_typescript::Number>))]
    pub sign_ins: Vec<u64>,
    /// What resets its password: a command on the server, never email.
    pub reset: String,
}

/// The suite's sign-in issuer the same login would be made at (ADR 0006: Nomen, an OpenID Connect
/// issuer).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct IssuerView {
    pub url: String,
}

/// One field the offer would send, and its value as it would go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SentField {
    /// `username`, `email`, `first_name`, `last_name`.
    pub field: String,
    pub value: String,
}

/// `GET /api/v1/identity/propagation`: the one-time offer to make the same login on the suite's
/// other products, shown once the account is set up and only when the hub names an issuer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PropagationAnswer {
    /// Whether to show the offer now: an issuer is configured, the account is complete, and the
    /// person has not answered.
    pub offered: bool,
    pub issuer: Option<IssuerView>,
    /// What saying yes would send; never the password.
    pub sends: Vec<SentField>,
    /// `yes` or `no` once they answered.
    pub answer: Option<String>,
}

/// `POST /api/v1/identity/propagation`: the person's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct PropagationSet {
    /// `yes` or `no`.
    pub answer: String,
}

/// `GET /api/v1/identity/password-reset`: whether this hub can mail a reset link, and the shortest
/// password it takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ResetAnswer {
    pub mail: bool,
    pub password_min: u32,
    pub sign_in: String,
}

/// `POST /api/v1/identity/password-reset/ask`: the address or username to mail a link to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ResetAsk {
    pub login: String,
}

/// The same answer whoever asked: a link went if the address has an account, live this long.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ResetAsked {
    pub sent: bool,
    pub minutes: u32,
}

/// `POST /api/v1/identity/password-reset`: the link's token and the new password.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ResetSet {
    pub token: String,
    pub password: String,
}

/// The password is changed and every session ended: where to sign in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ResetDone {
    pub next: String,
}

/// `POST /api/v1/identity/join`: a welcome link's token, to read what it gives (POA&M 325).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct WelcomeIn {
    pub token: String,
}

/// What a live welcome link gives its person: the address their account signs in with and their
/// first name, as staff typed them; what they receive (the plan, its features, a grant, their
/// friendly address), the team's note and their offers, as the engine wrote them from the invite
/// made for them; and the shortest password it takes. A link used, expired or unknown is refused
/// (`invalid_link`) and says nothing of the account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct WelcomeCheck {
    pub email: String,
    pub first_name: String,
    pub plan_name: Option<String>,
    pub receives: Vec<String>,
    pub note: String,
    pub offers: Vec<String>,
    /// The friendly address their space answers at, whole, when it was given one.
    pub address: Option<String>,
    pub password_min: u32,
}

/// `POST /api/v1/identity/join/password`: the welcome link's token and the first password.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct WelcomeSet {
    pub token: String,
    pub password: String,
}

/// The password is set and the browser signed in: where it goes now, the page that asks what
/// every account still says (their username and age attestation: the profile gate).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct WelcomeDone {
    pub next: String,
}
