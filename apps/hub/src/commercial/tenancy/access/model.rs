//! How a tenant holds its plan (increment 362, `.ai/archive/hub-tenancy/comped-plans-and-usage.md`).
//! The plan is what a tenant gets, a plan id from the site (`site.json` `plans`); its basis is
//! how it holds it. A comped plan is a plan given free, for a cohort such as friends and
//! family, until a day or for good: the same plan and limits a paying tenant has, counted
//! apart. Once it ends the tenant is on the site's default plan, read that way when its plan
//! is read, with nothing to run. A billing system (the cloud) sets `paid`.

use devagotchi_contracts::{BridgeError, BridgeResult, Edition};
use serde::Deserialize;

use crate::ops::flags::model::{Context, Declared, Fixed, Flag, Kind, Value, Where};

/// How a tenant holds its plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Basis {
    /// The operator's choice or the site's default, as every plan was before.
    #[default]
    Standard,
    /// Given free.
    Comped,
    /// A billing system set it.
    Paid,
}

impl Basis {
    pub const ALL: [Basis; 3] = [Basis::Standard, Basis::Comped, Basis::Paid];

    pub fn as_str(self) -> &'static str {
        match self {
            Basis::Standard => "standard",
            Basis::Comped => "comped",
            Basis::Paid => "paid",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|basis| basis.as_str() == text)
    }
}

/// The most characters a cohort and a note may have.
pub const COHORT_MAX: usize = 40;
pub const NOTE_MAX: usize = 200;

/// A plan as the operator gives it, and how it is held.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Grant {
    pub plan: String,
    pub basis: Basis,
    /// Groups tenants on the operator's pages: lowercase letters, digits and dashes.
    pub cohort: String,
    /// Why, in the operator's words.
    pub note: String,
    /// When a comped plan ends, in Unix seconds; `None`: it does not.
    pub ends_at: Option<u64>,
}

impl Grant {
    /// The plan `plan`, held as before.
    #[cfg(test)]
    pub fn standard(plan: &str) -> Self {
        Self {
            plan: plan.to_string(),
            ..Self::default()
        }
    }

    /// Refuse what the store would not keep straight: a cohort that is not a label, a note
    /// too long, an end on a plan that is not comped.
    pub fn check(&self) -> BridgeResult<()> {
        if !cohort_ok(&self.cohort) {
            return Err(BridgeError::new(
                "invalid_grant",
                format!(
                    "a cohort is lowercase letters, digits and dashes, at most {COHORT_MAX}: {:?} is not",
                    self.cohort
                ),
            ));
        }
        if self.note.chars().count() > NOTE_MAX {
            return Err(BridgeError::new(
                "invalid_grant",
                format!("a note is at most {NOTE_MAX} characters"),
            ));
        }
        if self.ends_at.is_some() && self.basis != Basis::Comped {
            return Err(BridgeError::new(
                "invalid_grant",
                "only a comped plan ends; a standard or paid plan holds until it is changed",
            ));
        }
        Ok(())
    }

    /// The grant in a line, for the audit chain: `pro, comped for friends-and-family until
    /// 2027-03-01`; a standard plan with no cohort is its plan id alone, as it always was.
    pub fn line(&self) -> String {
        let mut line = self.plan.clone();
        if self.basis != Basis::Standard {
            line.push_str(&format!(", {}", self.basis.as_str()));
        }
        if !self.cohort.is_empty() {
            line.push_str(&format!(" for {}", self.cohort));
        }
        if let Some(ends) = self.ends_at {
            line.push_str(&format!(" until {}", date_of(ends)));
        }
        line
    }
}

/// Whether `cohort` is empty or a label: lowercase ASCII letters, digits and dashes, not
/// starting or ending with a dash.
pub fn cohort_ok(cohort: &str) -> bool {
    cohort.is_empty()
        || (cohort.len() <= COHORT_MAX
            && !cohort.starts_with('-')
            && !cohort.ends_with('-')
            && cohort
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
}

/// Whether a comped plan that ends at `ends_at` has ended at `now`.
pub fn ended(basis: Basis, ends_at: Option<u64>, now: u64) -> bool {
    basis == Basis::Comped && ends_at.is_some_and(|ends| ends <= now)
}

/// The UTC midnight that starts `date` (`YYYY-MM-DD`), in Unix seconds; `None` when it is
/// not such a date or is before 1970.
pub fn day_start(date: &str) -> Option<u64> {
    let mut parts = date.trim().splitn(3, '-');
    let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
    if y.len() != 4 || m.len() != 2 || d.len() != 2 {
        return None;
    }
    let (y, m, d): (i64, i64, i64) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days_in = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=12).contains(&m) || d < 1 || d > days_in[(m - 1) as usize] {
        return None;
    }
    // Days from the civil date (Howard Hinnant's algorithm), the inverse of
    // `devagotchi_contracts::utc_rfc3339`'s.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days).ok().map(|days| days * 86_400)
}

/// `secs` as its UTC date, `YYYY-MM-DD`.
pub fn date_of(secs: u64) -> String {
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs);
    devagotchi_contracts::utc_rfc3339(time)[..10].to_string()
}

/// The operator's words for how a plan is held (`content/messages.json` `operator.grant`).
/// Plain text; `{cohort}` and `{ends}` are filled in where they are named.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrantCopy {
    pub basis: String,
    pub standard: String,
    pub comped: String,
    pub paid: String,
    pub cohort: String,
    pub ends: String,
    pub note: String,
    /// On a comped tenant's row: `{cohort}` and `{ends}`.
    pub comped_until: String,
    /// On a comped tenant's row with no end: `{cohort}`.
    pub comped_open: String,
    /// On a tenant whose comped plan ended: `{ends}`.
    pub comped_ended: String,
    /// An end that is not a date: `{ends}`.
    pub bad_date: String,
}

impl GrantCopy {
    /// The site's word for `basis`.
    pub fn word(&self, basis: Basis) -> &str {
        match basis {
            Basis::Standard => &self.standard,
            Basis::Comped => &self.comped,
            Basis::Paid => &self.paid,
        }
    }
}

/// Who may sign up, the hub's first ops flag (ADR 0027 point 1; `crate::ops::flags`): one of its
/// four words, changed in Cloud Admin › Sign-ups (`tenancy_sign_up_set`, `service:manage`) or by
/// `flags_set` (`settings:manage`), both through settings' one save path and on the chain. What it
/// ships with: nobody on a self-hosted hub (its owner adds people); anyone at once in a
/// development or CI build, where the tests and the local loop make accounts; and only with an
/// invite on the hosted service's own builds, so a fresh commercial install starts invite only
/// (ADR 0020). An install may start it otherwise with `DEVAGOTCHI_HUB_SIGN_UP_START`
/// (`crate::ops::settings::service::seed_sign_up`), kept once as staff's rule.
pub const SIGN_UP: Flag = Flag {
    key: "tenancy.sign_up",
    kind: Kind::Ops,
    default: Fixed::Text(Admission::InviteOnly.value()),
    rules: &[
        Declared {
            when: &[Where::Edition(Edition::SelfHosted)],
            value: Fixed::Text(Admission::Nobody.value()),
        },
        Declared {
            when: &[Where::Channel("dev")],
            value: Fixed::Text(Admission::Open.value()),
        },
        Declared {
            when: &[Where::Channel("ci")],
            value: Fixed::Text(Admission::Open.value()),
        },
    ],
    label: "Who may sign up: nobody, only with an invite, anyone onto the waiting list, or anyone at once.",
    off: "Sign-ups are closed on this hub.",
    ui: true,
    values: &[
        Admission::Nobody.value(),
        Admission::InviteOnly.value(),
        Admission::WaitingList.value(),
        Admission::Open.value(),
    ],
    home: Some("/cloud/signups/waiting#sign-up"),
};

/// The flags tenancy's access declares (`crate::ops::flags`).
pub const FLAGS: &[Flag] = &[SIGN_UP];

/// Who may sign up here now: the one decision (ADR 0020) that the engine's own refusal
/// (`begin_in`), the sign-in page's Sign-up tab (`identity::web::sign_in`), the app's sign-up
/// page (`identity_sign_up_get`), the landing's calls to action (`site::web::landing`) and the
/// service card (`/.well-known/devagotchi.json`) all read, so none of them offers a sign-up the
/// engine then refuses. It is the edition (a hub that takes no strangers has no sign-up: its
/// owner adds people) and the flag [`SIGN_UP`], evaluated for the hub (no caller: whoever signs
/// up is nobody yet).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    /// Nobody: the hub takes no strangers (a one-owner hub; its owner adds people).
    Nobody,
    /// Only with an invite code: sign-ups are closed (`closed`), and a live invite lets its
    /// holder in at once.
    InviteOnly,
    /// Anyone, who then waits to be let in (`early_access`); an invite lets its holder in at once.
    WaitingList,
    /// Anyone, in at once (`open`).
    Open,
}

impl Admission {
    pub const ALL: [Admission; 4] = [
        Admission::Nobody,
        Admission::InviteOnly,
        Admission::WaitingList,
        Admission::Open,
    ];

    /// This hub's now: its edition and the sign-up flag for it.
    pub fn of(config: &crate::engine::config::HubConfig) -> Self {
        Self::from_flag(
            config.hosting().takes_strangers(),
            config.flags(),
            crate::ops::telemetry::service::edition(config),
        )
    }

    /// From whether the hub takes strangers and the flag `flags` answer for a hub of `edition`.
    pub fn from_flag(
        takes_strangers: bool,
        flags: &crate::ops::flags::service::Flags,
        edition: Edition,
    ) -> Self {
        if !takes_strangers {
            return Self::Nobody;
        }
        let context = Context::hub(
            edition,
            crate::ops::diagnostics::BUILD,
            crate::ops::diagnostics::channel(),
        );
        match flags.get(SIGN_UP.key, &context).value {
            Value::Text(word) => Self::from_value(&word).unwrap_or(Self::InviteOnly),
            Value::Bool(_) => Self::InviteOnly,
        }
    }

    /// The flag's word for it: `nobody`, `invite_only`, `waiting_list`, `open`.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Nobody => "nobody",
            Self::InviteOnly => "invite_only",
            Self::WaitingList => "waiting_list",
            Self::Open => "open",
        }
    }

    /// The one the flag's word `value` names.
    pub fn from_value(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|each| each.value() == value)
    }

    /// The word the app's pages and the service card read (`identity_sign_up_get`'s `mode`, the
    /// console's `sign_up`, `/.well-known/devagotchi.json`): `none`, `closed`, `early_access` or
    /// `open`, as they said it before the flag.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Nobody => "none",
            Self::InviteOnly => "closed",
            Self::WaitingList => "early_access",
            Self::Open => "open",
        }
    }

    /// The one a page's word names (`as_str`): what Cloud Admin › Sign-ups sends.
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|each| each.as_str() == word)
    }

    /// Whether a sign-up can succeed here, with an invite where that is the only way.
    pub fn takes_sign_ups(self) -> bool {
        self != Self::Nobody
    }

    /// Whether only an invite code lets someone sign up.
    pub fn needs_invite(self) -> bool {
        self == Self::InviteOnly
    }
}
