//! Flags' one evaluator and its keeping: [`Flags::get`] answers a flag for a context from memory
//! (OpenFeature's evaluation details, never a failure); [`Flags::set`] keeps the rules staff set,
//! with a step on the home tenant's chain and a notice on `devagotchi_flags_changed`, and every
//! hub process reads them again on that notice ([`Flags::listen`], as the boards' changes are
//! heard). Only settings' save path calls `set` (`crate::ops::settings::service::save_flag`).

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

use devagotchi_contracts::{BridgeError, BridgeResult};

use devagotchi_contracts::Edition;

use super::model::{
    CONDITIONS_MAX, Condition, Context, DUE_SOON_DAYS, Due, ErrorCode, Evaluation, Flag, FlagKind,
    FlagView, Kind, LastDay, RULES_MAX, Reason, Rule, Shipped, Value, WORD_MAX, find, registry,
};
use super::store;
use crate::engine::store::{Store, secs, transaction, unsecs};
use crate::identity::accounts::tenants;

/// The channel a change is announced on.
pub const CHANGED: &str = "devagotchi_flags_changed";

/// The rules staff set on one flag, as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    pub rules: Vec<Rule>,
    pub changed_by: String,
    /// Unix seconds.
    pub changed_at: u64,
}

/// The hub's flags: what the code declares, and the rules staff set, in memory. One per hub, held
/// by its config (`HubConfig::flags`) so every part asks the same one; opened on the store when
/// the hub starts ([`Flags::attach`]).
#[derive(Default)]
pub struct Flags {
    /// Unset: a hub without its own store answers what the code declares, and keeps nothing.
    store: OnceLock<Store>,
    stored: RwLock<BTreeMap<String, Stored>>,
}

impl std::fmt::Debug for Flags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Flags")
            .field("kept", &self.store.get().is_some())
            .finish_non_exhaustive()
    }
}

/// Why a change was refused.
#[derive(Debug)]
pub enum Refused {
    /// No flag has this key.
    Unknown(String),
    /// The rules are not ones this flag takes: why.
    Invalid(String),
    /// The store did not answer (logged by the caller).
    Store(BridgeError),
}

/// `flag`'s value for `context`: the first of `stored` then its declared rules whose conditions
/// all hold, else its default. A rule whose value is not the flag's type answers the default,
/// with the error (OpenFeature 1.4.10: an evaluation returns the default, it never fails).
pub fn evaluate(flag: &Flag, stored: &[Rule], context: &Context) -> Evaluation {
    let default: Value = flag.default.into();
    let declared = flag.declared();
    let matched = stored
        .iter()
        .chain(declared.iter())
        .find(|rule| rule.when.iter().all(|condition| condition.holds(context)));
    let (value, reason, error_code) = match matched {
        Some(rule) if !flag.takes(&rule.value) => {
            (default, Reason::Error, Some(ErrorCode::TypeMismatch))
        }
        Some(rule) if rule.when.is_empty() => (rule.value.clone(), Reason::Static, None),
        Some(rule) => (rule.value.clone(), Reason::TargetingMatch, None),
        None => (default, Reason::Default, None),
    };
    Evaluation {
        key: flag.key.into(),
        variant: value.variant(),
        value,
        reason,
        error_code,
    }
}

/// The day `date` (`YYYY-MM-DD`) is, counted in days from 1970-01-01, when it is a date
/// (Howard Hinnant's days from civil, as `ops::analytics::http::date_of` goes the other way).
pub fn day_number(date: &str) -> Option<i64> {
    let mut parts = date.split('-').map(|part| part.parse::<i64>().ok());
    let (y, m, d) = (parts.next()??, parts.next()??, parts.next()??);
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// A release flag's last day `date`, seen on the day `today` (days from 1970-01-01).
pub fn last_day(date: &str, today: i64) -> LastDay {
    // A date that does not parse is as good as past: `tests::release` fails on it too.
    let days_left = day_number(date).map_or(-1, |day| day - today);
    LastDay {
        date: date.into(),
        days_left,
        due: if days_left < 0 {
            Due::Past
        } else if days_left <= DUE_SOON_DAYS {
            Due::Soon
        } else {
            Due::Ahead
        },
    }
}

/// `secs` (Unix seconds) as RFC 3339, as a browser reads a time.
pub fn rfc3339(secs: u64) -> String {
    devagotchi_contracts::utc_rfc3339(std::time::UNIX_EPOCH + Duration::from_secs(secs))
}

/// Why `rules` are not ones `flag` takes, if they are not.
pub fn invalid(flag: &Flag, rules: &[Rule]) -> Option<String> {
    if rules.len() > RULES_MAX {
        return Some(format!("A flag holds at most {RULES_MAX} rules."));
    }
    for (n, rule) in rules.iter().enumerate() {
        let n = n + 1;
        if rule.value.flag_type() != flag.flag_type() {
            return Some(format!(
                "Rule {n}'s value is not a {}: {} holds one.",
                match flag.flag_type() {
                    super::model::FlagType::Boolean => "true or false",
                    super::model::FlagType::String => "word",
                },
                flag.key
            ));
        }
        if !flag.takes(&rule.value) {
            return Some(format!(
                "Rule {n}'s value is not one {} takes: {}.",
                flag.key,
                flag.values.join(", ")
            ));
        }
        if rule.when.len() > CONDITIONS_MAX {
            return Some(format!(
                "Rule {n} has more than {CONDITIONS_MAX} conditions."
            ));
        }
        let words = rule.when.iter().filter_map(|condition| match condition {
            Condition::Account(word)
            | Condition::Tenant(word)
            | Condition::Role(word)
            | Condition::Plan(word)
            | Condition::Channel(word) => Some(word.as_str()),
            Condition::Edition(_) | Condition::Host(_) => None,
        });
        let text = match &rule.value {
            Value::Text(text) => Some(text.as_str()),
            Value::Bool(_) => None,
        };
        if let Some(bad) = words
            .chain(text)
            .find(|word| word.trim().is_empty() || word.chars().count() > WORD_MAX)
        {
            return Some(format!(
                "Rule {n} names {bad:?}: a word of 1 to {WORD_MAX} characters is needed."
            ));
        }
    }
    None
}

impl Flags {
    /// The flags on `store`: the rules staff set, read now.
    pub async fn open(store: Store) -> BridgeResult<Self> {
        let flags = Self::default();
        flags.attach(store).await?;
        Ok(flags)
    }

    /// Keep these flags on `store` from now on, and read the rules staff set there: what the hub
    /// does once at start. A second store is refused, so a hub's flags have one home.
    pub async fn attach(&self, store: Store) -> BridgeResult<()> {
        self.store.set(store).map_err(|_| {
            BridgeError::new("invalid_config", "the flags are kept on a store already")
        })?;
        self.reload().await
    }

    /// What the hub does at start: keep these flags on `store`, read the rules staff set there,
    /// and read them again whenever any hub process changes one (a listener on `url`).
    pub async fn serve(self: &Arc<Self>, store: Store, url: &str) -> BridgeResult<()> {
        self.attach(store).await?;
        let listener = Self::listener(url).await?;
        tokio::spawn(Arc::clone(self).listen(listener));
        Ok(())
    }

    /// Read the rules staff set again.
    pub async fn reload(&self) -> BridgeResult<()> {
        let Some(store) = self.store.get() else {
            return Ok(());
        };
        let rows = transaction!(store, |connection| { Ok(store::all(connection).await?) })?;
        let mut stored = BTreeMap::new();
        for row in rows {
            match serde_json::from_str::<Vec<Rule>>(&row.rules) {
                Ok(rules) => {
                    stored.insert(
                        row.key,
                        Stored {
                            rules,
                            changed_by: row.changed_by,
                            changed_at: unsecs(row.changed_at),
                        },
                    );
                }
                // A row the hub cannot read is skipped, so the flag answers what the code
                // declares; said, never silent.
                Err(error) => {
                    tracing::error!(target: "hub", key = %row.key, "flags: unreadable rules: {error}")
                }
            }
        }
        *self.stored.write().expect("flags lock") = stored;
        Ok(())
    }

    /// The rules staff set on `key`, if any.
    pub fn stored(&self, key: &str) -> Option<Stored> {
        self.stored.read().expect("flags lock").get(key).cloned()
    }

    /// `key`'s value for `context`, and why: the default with `FLAG_NOT_FOUND` for a key no
    /// domain declares.
    pub fn get(&self, key: &str, context: &Context) -> Evaluation {
        let Some(flag) = find(key) else {
            return Evaluation {
                key: key.into(),
                value: Value::Bool(false),
                variant: "off".into(),
                reason: Reason::Error,
                error_code: Some(ErrorCode::FlagNotFound),
            };
        };
        let stored = self.stored(key).map(|stored| stored.rules);
        evaluate(flag, stored.as_deref().unwrap_or_default(), context)
    }

    /// Whether boolean flag `key` is on for `context`.
    pub fn on(&self, key: &str, context: &Context) -> bool {
        self.get(key, context).on()
    }

    /// `flag` as staff see it, evaluated for `context` and for someone signed out, on the day
    /// `today` (days from 1970-01-01).
    pub fn view(&self, flag: &Flag, context: &Context, today: i64) -> FlagView {
        let stored = self.stored(flag.key);
        let hub = |edition| Context::hub(edition, &context.build, &context.channel);
        FlagView {
            key: flag.key.into(),
            label: flag.label.into(),
            owner: flag.owner().into(),
            kind: match flag.kind {
                Kind::Release { .. } => FlagKind::Release,
                Kind::Ops => FlagKind::Ops,
            },
            remove_by: match flag.kind {
                Kind::Release { remove_by } => Some(remove_by.into()),
                Kind::Ops => None,
            },
            last_day: match flag.kind {
                Kind::Release { remove_by } => Some(last_day(remove_by, today)),
                Kind::Ops => None,
            },
            flag_type: flag.flag_type(),
            values: flag.values.iter().map(|word| (*word).into()).collect(),
            default: flag.default.into(),
            declared: flag.declared(),
            shipped: [Edition::SelfHosted, Edition::Hosted]
                .into_iter()
                .map(|edition| Shipped {
                    edition,
                    value: evaluate(flag, &[], &hub(edition)).value,
                })
                .collect(),
            rules: stored.as_ref().map(|s| s.rules.clone()).unwrap_or_default(),
            changed_by: stored.as_ref().map(|s| s.changed_by.clone()),
            changed_at: stored.as_ref().map(|s| rfc3339(s.changed_at)),
            ui: flag.ui,
            evaluation: self.get(flag.key, context),
            signed_out: self.get(flag.key, &hub(context.edition)),
            home: flag.home.map(str::to_string),
        }
    }

    /// Every flag, evaluated for `context`, by key, on the day `today`.
    pub fn views(&self, context: &Context, today: i64) -> Vec<FlagView> {
        let mut flags: Vec<&Flag> = registry().collect();
        flags.sort_by_key(|flag| flag.key);
        flags
            .into_iter()
            .map(|flag| self.view(flag, context, today))
            .collect()
    }

    /// Keep `rules` for `key` as `by` (none: back to what the code declares), a step on the home
    /// tenant's chain (`flags.changed`) in the same transaction, announced to every hub process;
    /// in force here at once. What the chain recorded.
    pub async fn set(&self, by: &str, key: &str, rules: &[Rule]) -> Result<String, Refused> {
        let flag = find(key).ok_or_else(|| Refused::Unknown(key.into()))?;
        if let Some(why) = invalid(flag, rules) {
            return Err(Refused::Invalid(why));
        }
        let Some(store) = self.store.get() else {
            return Err(Refused::Store(BridgeError::new(
                "unavailable",
                "this hub keeps no flags of its own",
            )));
        };
        let json = serde_json::to_string(rules)
            .map_err(|error| Refused::Store(BridgeError::new("unavailable", error.to_string())))?;
        let detail = if rules.is_empty() {
            format!("{key}: as declared")
        } else {
            format!("{key}: {json}")
        };
        let now = crate::engine::system::now_secs();
        transaction!(store, |connection| {
            if rules.is_empty() {
                store::clear_in(connection, key).await?;
            } else {
                store::put_in(connection, key, &json, by, secs(now)).await?;
            }
            let home = tenants::home_in(connection).await?;
            store.scope(connection, &home).await?;
            tenants::record_in(connection, &home, by, "flags.changed", &detail, now).await?;
            store::announce_in(connection, CHANGED, key).await?;
            Ok(())
        })
        .map_err(Refused::Store)?;
        self.reload().await.map_err(Refused::Store)?;
        Ok(format!("flags.changed {detail}"))
    }

    /// A listener on `url` for the changes other hub processes make.
    pub async fn listener(url: &str) -> BridgeResult<sqlx::postgres::PgListener> {
        let mut listener = sqlx::postgres::PgListener::connect(url)
            .await
            .map_err(crate::engine::store::store_error)?;
        listener
            .listen(CHANGED)
            .await
            .map_err(crate::engine::store::store_error)?;
        Ok(listener)
    }

    /// Read the rules again on every change announced, and when the listener reconnected (a
    /// notice may have been missed), for as long as the hub runs.
    pub async fn listen(self: Arc<Self>, mut listener: sqlx::postgres::PgListener) {
        loop {
            match listener.try_recv().await {
                Ok(Some(_)) => {}
                Ok(None) => {
                    tracing::warn!(target: "hub", "flags: the change listener reconnected; reading the flags again");
                }
                Err(error) => {
                    tracing::error!(target: "hub", "flags: change notices unavailable: {error}");
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    continue;
                }
            }
            if let Err(error) = self.reload().await {
                tracing::error!(target: "hub", code = %error.code, "flags: reading them again: {}", error.message);
            }
        }
    }
}
