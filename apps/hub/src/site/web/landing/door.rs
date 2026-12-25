//! How a stranger gets in here now, as the engine answers it (POA&M 65): who may sign up
//! (`tenancy::access::Admission`), whether their AI app's first connect makes their account
//! (`HubConfig::connects_anonymously`), and the sign-ins the sign-in page offers. The landing's
//! words for a hosted hub are chosen by it (`hosted.<entry>` in `landing.json`, over `hosted`)
//! and name the sign-ins offered (`{ways}`, in the site's words): the page never promises a way
//! in that the hub does not have.

use crate::site::{Ctx, Front, Variants};
use crate::{AppState, commercial::tenancy::access::Admission};

/// The placeholder the entry's key rides in while the page is drawn ([`pick`]).
pub(super) const ENTRY: &str = "entry";

/// How a stranger gets in now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Door {
    pub admission: Admission,
    /// Their AI app's first connect makes their account (and its space) at once.
    pub connects: bool,
    /// The sign-in providers offered now, by their labels, in the site's order. A password with
    /// an email is always offered too, and is said last (`landing.json` `ways.email`).
    pub providers: Vec<String>,
}

impl From<Admission> for Door {
    /// A door with only `admission` known: no first-connect account, no provider.
    fn from(admission: Admission) -> Self {
        Self {
            admission,
            connects: false,
            providers: Vec::new(),
        }
    }
}

impl Door {
    /// This hub's now: the rule, the first connect, and the providers its sign-in page offers.
    pub fn of(state: &AppState) -> Self {
        let config = &state.hub.config;
        let site = config.site();
        let mut providers = state
            .passkeys
            .as_ref()
            .map(|hub| hub.providers.current())
            .unwrap_or_default();
        providers.sort_by_key(|provider| site.sign_in_rank(provider.config.name()));
        Self {
            admission: Admission::of(config),
            connects: config.connects_anonymously(),
            providers: providers
                .iter()
                .map(|p| site.label(p.config.name(), &p.config.label()).to_string())
                .collect(),
        }
    }

    /// Which words a hosted hub's landing takes (`hosted.<this>`): `none` (nobody signs up),
    /// `invite` (only with an invite), `waiting` (a waiting list), `connect` (anyone, their AI's
    /// first connect making the account) or `open` (anyone, by signing up).
    pub fn entry(&self) -> &'static str {
        match self.admission {
            Admission::Nobody => "none",
            Admission::InviteOnly => "invite",
            Admission::WaitingList => "waiting",
            Admission::Open if self.connects => "connect",
            Admission::Open => "open",
        }
    }

    /// Every key [`Door::entry`] gives, for the site's checks.
    pub const ENTRIES: [&'static str; 5] = ["none", "invite", "waiting", "connect", "open"];

    /// `{ways}`: the sign-ins offered, in the site's words ("Google, GitHub or your email").
    pub(super) fn ways(&self, ctx: &Ctx) -> String {
        let words = &ctx.site.landing.ways;
        let mut all: Vec<String> = self.providers.clone();
        all.push(ctx.plain(&words.email));
        match all.split_last() {
            Some((last, [])) => last.clone(),
            Some((last, rest)) => format!("{}{}{last}", rest.join(&words.separator), words.last),
            None => String::new(),
        }
    }
}

/// The copy for `front`, or `None` where the site gives none: on a hosted hub, the words for how
/// a stranger gets in now (`hosted.<entry>`) before the hosted words and the default.
pub(super) fn pick<'v, T>(ctx: &Ctx, variants: &'v Variants<T>, front: Front) -> Option<&'v T> {
    match (front, ctx.var(ENTRY)) {
        (Front::Hosted, Some(entry)) => variants.pick(&format!("hosted.{entry}")),
        _ => variants.pick(front.key()),
    }
}
