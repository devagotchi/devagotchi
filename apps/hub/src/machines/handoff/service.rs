//! The hand-offs made in the last [`KEPT_FOR`], in memory: each bound to the account it was
//! made for, which alone opens its page.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use devagotchi_contracts::OfferedLink;

/// How long a hand-off's page works: a sign-in page's code expires in about as long.
pub const KEPT_FOR: Duration = Duration::from_secs(15 * 60);
/// The most hand-offs kept at once; the oldest goes first.
const MOST: usize = 1000;

/// One link sent to a person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandOff {
    pub id: String,
    /// The account it was made for, the only one that opens its page.
    pub account: String,
    pub machine: String,
    pub operation_id: String,
    pub url: String,
    pub host: String,
    pub code: Option<String>,
    pub made_at: u64,
    /// The person said they did not ask for it.
    pub refused: bool,
}

/// The site `url` opens: its host, lowercased, without a user or port.
pub fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    let host = if host.starts_with('[') {
        host.split(']')
            .next()
            .unwrap_or(host)
            .trim_start_matches('[')
    } else {
        host.split(':').next().unwrap_or(host)
    };
    host.to_ascii_lowercase()
}

#[derive(Debug, Default)]
pub struct HandOffs(Mutex<HashMap<String, HandOff>>);

impl HandOffs {
    fn kept(&self, now: u64) -> std::sync::MutexGuard<'_, HashMap<String, HandOff>> {
        let mut kept = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        kept.retain(|_, handoff| now < handoff.made_at + KEPT_FOR.as_secs());
        while kept.len() >= MOST {
            let oldest = kept
                .values()
                .min_by_key(|handoff| handoff.made_at)
                .map(|handoff| handoff.id.clone());
            match oldest {
                Some(id) => kept.remove(&id),
                None => break,
            };
        }
        kept
    }

    /// Keep `link` of `operation_id` on `machine` for `account`, at `now`.
    pub fn keep(
        &self,
        account: &str,
        machine: &str,
        operation_id: &str,
        link: &OfferedLink,
        now: u64,
    ) -> HandOff {
        let handoff = HandOff {
            id: format!("ho_{}", hex::encode(crate::engine::system::random::<16>())),
            account: account.to_string(),
            machine: machine.to_string(),
            operation_id: operation_id.to_string(),
            url: link.url.clone(),
            host: host_of(&link.url),
            code: link.code.clone(),
            made_at: now,
            refused: false,
        };
        self.kept(now).insert(handoff.id.clone(), handoff.clone());
        handoff
    }

    /// `id`, when it is `account`'s and still kept at `now`.
    pub fn of(&self, id: &str, account: &str, now: u64) -> Option<HandOff> {
        self.kept(now)
            .get(id)
            .filter(|handoff| handoff.account == account)
            .cloned()
    }

    /// The person said they did not ask for `id`: it is marked, and its page says so.
    pub fn refuse(&self, id: &str, account: &str, now: u64) -> Option<HandOff> {
        let mut kept = self.kept(now);
        let handoff = kept
            .get_mut(id)
            .filter(|handoff| handoff.account == account)?;
        handoff.refused = true;
        Some(handoff.clone())
    }
}

/// Which of an operation's `links` to send: `index` (from 0), else the newest. Refused when its
/// output offers none, when there is no such one, and when it is on the machine itself.
pub fn choose(
    links: &[OfferedLink],
    index: Option<u32>,
) -> devagotchi_contracts::BridgeResult<&OfferedLink> {
    use devagotchi_contracts::BridgeError;
    if links.is_empty() {
        return Err(BridgeError::new(
            "no_link",
            "its output asks nobody to open a link yet: read it again once the program prints its sign-in page (it must run with interactive)",
        ));
    }
    let at = index.map_or(links.len() - 1, |index| index as usize);
    let link = links.get(at).ok_or_else(|| {
        BridgeError::new(
            "no_link",
            format!("its output offers {} links, counted from 0", links.len()),
        )
    })?;
    if link.local {
        return Err(BridgeError::new(
            "link_on_machine",
            "that link is on the machine itself, which a phone cannot open: start the sign-in in its device-code or no-browser mode (gh auth login, az login --use-device-code, --no-browser) and send that link",
        ));
    }
    Ok(link)
}
