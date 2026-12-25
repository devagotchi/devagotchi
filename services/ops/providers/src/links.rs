//! The operator's links: the pages of a vendor a person opens to make a credential
//! ([`Link`], an entry's `links`), what the setup plan resolves `catalog:<kind>/<id>#<link-id>`
//! to, and the format every link is held to, here and in `deploy/setup.json`: `https://`, on a
//! host the entry already names, `{domain}` its one placeholder, and every query parameter it
//! sets named in `params` (each documented on `docs`; none invented).

use crate::{Link, Provider};

/// The one placeholder a link may hold: the service's domain, filled by whoever shows it.
pub const LINK_PLACEHOLDERS: [&str; 1] = ["domain"];

impl Provider {
    /// The URL of one of its links. `create` falls back to `get_credentials.url`, the page every
    /// entry names, for an entry that has no `create` link of its own yet.
    pub fn link_url(&self, id: &str) -> Option<&str> {
        match self.links.get(id) {
            Some(link) => Some(&link.url),
            None if id == "create" => Some(&self.get_credentials.url),
            None => None,
        }
    }

    /// The registered domains the entry names already: its website, its credentials page and
    /// its documentation. A link of its own is on one of them.
    pub fn hosts(&self) -> Vec<String> {
        let mut out: Vec<String> = [self.website.as_str(), self.get_credentials.url.as_str()]
            .into_iter()
            .chain(self.verification.docs.iter().map(String::as_str))
            .filter_map(registered)
            .collect();
        out.sort();
        out.dedup();
        out
    }
}

/// What is wrong with a link, in plain words; empty when nothing is. `hosts` are the
/// registered domains it may be on ([`Provider::hosts`]).
pub fn link_problems(id: &str, link: &Link, hosts: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut say = |what: String| problems.push(format!("{id}: {what}"));
    if id.is_empty()
        || !id.starts_with(|c: char| c.is_ascii_lowercase())
        || !id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        say("a link id is [a-z][a-z0-9-]*".into());
    }
    for (field, url) in [("url", &link.url), ("docs", &link.docs)] {
        match registered(url) {
            None => say(format!("{field} {url} is not an https:// address")),
            Some(domain) if !hosts.contains(&domain) => say(format!(
                "{field} {url} is on {domain}, which the entry does not name"
            )),
            Some(_) => {}
        }
    }
    for name in crate::placeholders(&link.url) {
        if !LINK_PLACEHOLDERS.contains(&name) {
            say(format!("{{{name}}} is no link placeholder"));
        }
    }
    let set = query_params(&link.url);
    let named: Vec<&str> = link.params.iter().map(String::as_str).collect();
    if set != named {
        say(format!("it sets {set:?}, and params names {named:?}"));
    }
    if link.label.trim().is_empty() || link.label.contains('\n') || link.label.chars().count() > 120
    {
        say("its label is one line of at most 120 characters".into());
    }
    let date = link.read.as_bytes();
    let digits = |range: std::ops::Range<usize>| date[range].iter().all(u8::is_ascii_digit);
    if date.len() != 10
        || date[4] != b'-'
        || date[7] != b'-'
        || !digits(0..4)
        || !digits(5..7)
        || !digits(8..10)
    {
        say(format!("read {} is not YYYY-MM-DD", link.read));
    }
    problems
}

/// The query parameters a URL sets, in order: the names before `=` between `?` and `#`.
pub fn query_params(url: &str) -> Vec<&str> {
    let before_fragment = url.split('#').next().unwrap_or(url);
    match before_fragment.split_once('?') {
        None => Vec::new(),
        Some((_, query)) => query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| pair.split('=').next().unwrap_or(pair))
            .collect(),
    }
}

/// An `https://` URL's registered domain, its host's last two labels (`dash.cloudflare.com` is
/// on `cloudflare.com`); `None` for anything else. None of the catalog's hosts is under a
/// two-label public suffix.
pub fn registered(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    if rest.chars().any(char::is_whitespace) {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next()?.to_ascii_lowercase();
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 || labels.iter().any(|label| label.is_empty()) {
        return None;
    }
    Some(labels[labels.len() - 2..].join("."))
}
