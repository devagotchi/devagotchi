//! The links an interactive program's output asks a person to open (`InteractiveView::links`):
//! a CLI sign-in's page (`gh auth login`, `az login --use-device-code`, `wrangler login`) and
//! the code it says to enter there. The hub hands one to the person's phone
//! (`operation_hand_off`, Desktop Commander parity C8). Read from the output each time, like the
//! prompt (`prompt.rs`), never kept.
//!
//! A link counts only when the words near it ask a person to act (open, visit, sign in,
//! authorize, a device): a URL in a build log is not offered. A link on the machine itself
//! (`localhost`) is offered marked `local`: a phone cannot open it.

use std::sync::LazyLock;

use devagotchi_contracts::{LONGEST_OFFERED_LINK, MOST_OFFERED_LINKS, OfferedLink};
use regex::Regex;

static URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https?://[^\s"'<>`\x07]+"#).expect("compiles"));
/// Words that ask a person to open a link, on its line or the line before.
static ASKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:open|visit|go to|navigate|browser|sign[ -]?in|log[ -]?in|authenticat\w*|authori[sz]\w*|device|verify)\b",
    )
    .expect("compiles")
});
/// A code to enter: after its name (`one-time code: ABCD-1234`, `enter the code ABCDEFGHI`),
/// in capitals and digits, with a dash, or eight to ten long with a letter in it.
static CODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i:\b(?:user|device|one-time|verification|confirmation)?[ -]?code\b)[^A-Za-z0-9\n]{0,24}([A-Z0-9]{3,8}(?:-[A-Z0-9]{3,8})+|[A-Z0-9]{8,10})\b",
    )
    .expect("compiles")
});

/// Whether `code` looks like one a page asks for, not a number: a dash, or a letter in it.
fn plausible(code: &str) -> bool {
    code.contains('-') || code.chars().any(|c| c.is_ascii_uppercase())
}

/// Whether `url` names this machine, which a phone cannot reach.
fn on_this_machine(url: &str) -> bool {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    let host = if host.starts_with('[') {
        host.split(']').next().map_or(host, |inside| &inside[1..])
    } else {
        host.split(':').next().unwrap_or(host)
    };
    matches!(host, "localhost" | "127.0.0.1" | "::1" | "0.0.0.0")
}

/// The links `text` (the output's end, escapes removed) offers, oldest first, at most
/// [`MOST_OFFERED_LINKS`].
pub(super) fn offered(text: &str) -> Vec<OfferedLink> {
    let lines: Vec<&str> = text.lines().collect();
    let mut links: Vec<OfferedLink> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let before = at.checked_sub(1).map_or("", |previous| lines[previous]);
        if !ASKS.is_match(line) && !ASKS.is_match(before) {
            continue;
        }
        for found in URL.find_iter(line) {
            let url = found
                .as_str()
                .trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '}', '\'', '"']);
            if url.len() > LONGEST_OFFERED_LINK || url.ends_with("://") {
                continue;
            }
            let near = lines[at.saturating_sub(3)..(at + 4).min(lines.len())].join("\n");
            let code = CODE
                .captures_iter(&near)
                .filter_map(|captures| captures.get(1))
                .map(|code| code.as_str())
                .find(|code| plausible(code))
                .map(str::to_owned);
            links.retain(|link| link.url != url);
            links.push(OfferedLink {
                url: url.to_owned(),
                code,
                local: on_this_machine(url),
            });
        }
    }
    let extra = links.len().saturating_sub(MOST_OFFERED_LINKS);
    links.drain(..extra);
    links
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(url: &str, code: Option<&str>, local: bool) -> OfferedLink {
        OfferedLink {
            url: url.into(),
            code: code.map(str::to_owned),
            local,
        }
    }

    #[test]
    fn a_cli_sign_in_offers_its_page_and_its_code() {
        // GitHub's CLI prints the code before the page.
        let gh = "? How would you like to authenticate GitHub CLI? Login with a web browser\n\n! First copy your one-time code: ABCD-1234\nPress Enter to open https://github.com/login/device in your browser... ";
        assert_eq!(
            offered(gh),
            [link(
                "https://github.com/login/device",
                Some("ABCD-1234"),
                false
            )]
        );
        // Azure's device code, after the page, nine capitals.
        let az = "To sign in, use a web browser to open the page https://microsoft.com/devicelogin and enter the code FJ3KQ9XWZ to authenticate.";
        assert_eq!(
            offered(az),
            [link(
                "https://microsoft.com/devicelogin",
                Some("FJ3KQ9XWZ"),
                false
            )]
        );
        // A page with no code.
        let wrangler = "Attempting to login via OAuth...\nOpening a link in your default browser: https://dash.cloudflare.com/oauth2/auth?response_type=code&client_id=54d1";
        assert_eq!(
            offered(wrangler),
            [link(
                "https://dash.cloudflare.com/oauth2/auth?response_type=code&client_id=54d1",
                None,
                false
            )]
        );
    }

    #[test]
    fn a_link_on_the_machine_itself_is_marked_local() {
        let local = "Please visit http://localhost:8085/callback?state=x to finish signing in";
        assert_eq!(
            offered(local),
            [link("http://localhost:8085/callback?state=x", None, true)]
        );
        assert!(on_this_machine("http://127.0.0.1:9/x"));
        assert!(on_this_machine("http://[::1]:9/x"));
        assert!(on_this_machine("http://user@localhost/x"));
        assert!(!on_this_machine("https://localhost.example.com/x"));
    }

    #[test]
    fn a_url_nobody_is_asked_to_open_is_not_offered() {
        let build = "npm http fetch GET 200 https://registry.npmjs.org/left-pad 31ms\nadded 1 package in 2s\nexit code 0\nsee https://docs.example.com/errors/E1001.";
        assert!(offered(build).is_empty(), "{:?}", offered(build));
        // A number named code is not one to enter.
        let numbers = "Open https://example.com/x (status code 20000000)";
        assert_eq!(
            offered(numbers),
            [link("https://example.com/x", None, false)]
        );
    }

    #[test]
    fn the_newest_few_are_kept_and_a_repeat_counts_once() {
        let many: String = (0..6)
            .map(|n| format!("Open https://example.com/{n} to sign in\n"))
            .chain(std::iter::once(
                "Open https://example.com/5 to sign in\n".to_string(),
            ))
            .collect();
        let urls: Vec<String> = offered(&many).into_iter().map(|link| link.url).collect();
        assert_eq!(
            urls,
            [
                "https://example.com/3",
                "https://example.com/4",
                "https://example.com/5"
            ]
        );
        let long = format!("Open https://example.com/{} now", "a".repeat(3000));
        assert!(offered(&long).is_empty());
    }
}
