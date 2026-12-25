//! The command line an installer runs on the server: `devagotchi hub providers connect`, which
//! takes each secret from the terminal or stdin and never from an argument, and `devagotchi hub
//! dns status` and `fix`, which plans and changes nothing until it is told yes.

use std::ffi::OsString;
use std::path::PathBuf;

use super::answer::by_hand;
use super::{TOKEN, World, bare, chain, world};
use crate::deployment::dns::cli::{Act, Deps, DnsCommand, Records};
use crate::deployment::dns::model::Address;
use crate::deployment::dns::model::DnsFix;
use crate::engine::cli::{Command, parse_args};
use crate::ops::providers::cli::ProvidersCommand;

#[cfg(unix)]
const STATE: &str = "/s";
#[cfg(windows)]
const STATE: &str = r"C:\s";
#[cfg(unix)]
const CONFIG: &str = "/c.json";
#[cfg(windows)]
const CONFIG: &str = r"C:\c.json";

fn parse(words: &[&str]) -> Result<Command, String> {
    parse_args(words.iter().map(OsString::from)).map_err(|error| error.message)
}

#[test]
fn the_dns_and_providers_verbs_take_their_forms_and_no_secret_argument() {
    fn with(words: &[&'static str]) -> Vec<&'static str> {
        let paths = ["--state-dir", STATE, "--config", CONFIG];
        words.iter().copied().chain(paths).collect()
    }
    assert_eq!(
        parse(&with(&["dns", "status"])).unwrap(),
        Command::Dns(DnsCommand::Records(Records {
            state: PathBuf::from(STATE),
            config: PathBuf::from(CONFIG),
            act: Act::Status,
        }))
    );
    assert_eq!(
        parse(&with(&[
            "dns",
            "fix",
            "--host",
            "app.example.com",
            "--replace",
            "app.example.com",
            "--yes",
            "--host",
            "auth.example.com",
        ]))
        .unwrap(),
        Command::Dns(DnsCommand::Records(Records {
            state: PathBuf::from(STATE),
            config: PathBuf::from(CONFIG),
            act: Act::Fix {
                hosts: vec!["app.example.com".into(), "auth.example.com".into()],
                replace: vec!["app.example.com".into()],
                yes: true,
            },
        }))
    );
    assert_eq!(
        parse(&with(&[
            "providers",
            "connect",
            "cloudflare",
            "--label",
            "Zone"
        ]))
        .unwrap(),
        Command::Providers(ProvidersCommand {
            state: PathBuf::from(STATE),
            config: PathBuf::from(CONFIG),
            entry: "cloudflare".into(),
            kind: None,
            label: Some("Zone".into()),
        })
    );
    for bad in [
        with(&["dns"]),
        with(&["dns", "status", "--yes"]),
        with(&["dns", "status", "--host", "app.example.com"]),
        with(&["dns", "fix", "--yes", "--yes"]),
        vec!["dns", "status", "--config", CONFIG],
        vec!["dns", "status", "--state-dir", "s", "--config", CONFIG],
        with(&["providers", "connect"]),
        with(&["providers", "add", "cloudflare"]),
        with(&["providers", "connect", "cloudflare", "--kind", "chat"]),
        // A secret never comes from the command line, where the shell keeps it.
        with(&["providers", "connect", "cloudflare", "--api_token", TOKEN]),
        with(&["providers", "connect", "cloudflare", "--token", TOKEN]),
    ] {
        let refused = parse(&bad).expect_err(&format!("{bad:?}"));
        assert!(!refused.contains(TOKEN), "{refused}");
    }
}

fn deps(world: &World) -> Deps<'_> {
    Deps {
        dns: &world.hub.hub.dns,
        config: &world.hub.config,
        reach: crate::deployment::dns::service::Reach {
            providers: world.providers(),
            untried: true,
        },
        accounts: &world.hub.accounts,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dns_fix_prints_its_plan_and_changes_nothing_until_yes_is_typed() {
    let world = or_skip!(world());
    by_hand(&world);
    let asked = DnsFix {
        hosts: vec![],
        replace: vec!["app.example.localhost".into()],
    };

    let mut out = Vec::new();
    crate::deployment::dns::cli::fix(
        &mut &b"no\n"[..],
        &mut out,
        &deps(&world),
        asked.clone(),
        false,
    )
    .await
    .unwrap();
    let said = String::from_utf8(out).unwrap();
    for line in [
        "www.example.localhost: create A 203.0.113.7",
        "app.example.localhost: delete CNAME preview.example.net (proxied)",
        "app.example.localhost: create A 203.0.113.7",
        "auth.example.localhost: update A 198.51.100.4 to A 203.0.113.7",
        "leave mcp.example.localhost: Its A record 203.0.113.7 is proxied",
        "Type yes to make 5 changes at Cloudflare: Nothing was changed.",
    ] {
        assert!(said.contains(line), "{line:?} in:\n{said}");
    }
    assert!(world.vendor.writes().is_empty(), "a plan changes nothing");

    let mut out = Vec::new();
    crate::deployment::dns::cli::fix(&mut &b"yes\n"[..], &mut out, &deps(&world), asked, false)
        .await
        .unwrap();
    let said = String::from_utf8(out).unwrap();
    assert!(
        said.contains("done app.example.localhost: create A 203.0.113.7"),
        "{said}"
    );
    assert!(said.contains("left mcp.example.localhost"), "{said}");
    assert_eq!(world.vendor.at("app.example.localhost"), ["A 203.0.113.7"]);
    let events = chain(&world).await;
    let by: Vec<&String> = events
        .iter()
        .filter(|(_, event, _)| event.starts_with("dns."))
        .map(|(actor, _, _)| actor)
        .collect();
    assert_eq!(by.len(), 5, "{events:?}");
    assert!(by.iter().all(|actor| *actor == "server"), "{by:?}");

    // Again with --yes: nothing left to change but the host it may not replace.
    let mut out = Vec::new();
    crate::deployment::dns::cli::fix(
        &mut &b""[..],
        &mut out,
        &deps(&world),
        DnsFix {
            hosts: vec![],
            replace: vec![],
        },
        true,
    )
    .await
    .unwrap();
    let said = String::from_utf8(out).unwrap();
    assert!(said.contains("Nothing to change."), "{said}");

    let mut out = Vec::new();
    crate::deployment::dns::cli::status(
        &mut out,
        &world.hub.hub.dns,
        &world.hub.config,
        crate::deployment::dns::service::Reach {
            providers: world.providers(),
            untried: true,
        },
    )
    .await
    .unwrap();
    let said = String::from_utf8(out).unwrap();
    assert!(
        said.contains("right     app.example.localhost A 203.0.113.7"),
        "{said}"
    );
    assert!(said.contains("elsewhere mcp.example.localhost"), "{said}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn providers_connect_reads_the_token_from_stdin_and_prints_only_its_hint() {
    let world = or_skip!(bare(Some(Address {
        ipv4: Some(super::IPV4),
        ipv6: None,
    })));
    let cloudflare = crate::ops::providers::cli::entry("cloudflare", None).unwrap();
    let credentials =
        crate::ops::providers::cli::read_lines(cloudflare, &mut format!("{TOKEN}\r\n").as_bytes())
            .unwrap();
    let mut out = Vec::new();
    crate::ops::providers::cli::connect(
        world.providers(),
        &world.hub.hub.audit,
        cloudflare,
        None,
        credentials,
        &mut out,
    )
    .await
    .unwrap();
    let said = String::from_utf8(out).unwrap();
    assert!(
        said.starts_with("Connected Cloudflare (Cloudflare, prv-"),
        "{said}"
    );
    assert!(said.contains(", in use"), "{said}");
    assert!(said.contains("api_token kept sealed: …7a1c"), "{said}");
    assert!(!said.contains(TOKEN), "{said}");
    let audited = world.hub.hub.audit.after(0, 10_000).await.unwrap();
    assert!(
        audited
            .iter()
            .any(|line| line.tool == "providers.connect" && line.via == "cli"),
        "{audited:?}"
    );

    // Connected so, it is the DNS provider the hub reads.
    let answer = crate::deployment::dns::service::answer(
        &world.hub.hub.dns,
        &world.hub.config,
        crate::deployment::dns::service::Reach {
            providers: world.providers(),
            untried: true,
        },
        true,
    )
    .await
    .unwrap();
    assert_eq!(
        answer.reading,
        crate::deployment::dns::model::DnsReading::Read,
        "{answer:?}"
    );

    // A wrong token keeps nothing, and its refusal does not repeat it.
    let refused = crate::ops::providers::cli::connect(
        world.providers(),
        &world.hub.hub.audit,
        cloudflare,
        Some("Second".into()),
        crate::ops::providers::cli::read_lines(cloudflare, &mut &b"not-the-token\n"[..]).unwrap(),
        &mut Vec::new(),
    )
    .await
    .unwrap_err();
    assert_eq!(refused.code, "credentials_refused");
    assert!(
        !refused.message.contains("not-the-token"),
        "{}",
        refused.message
    );
    assert_eq!(world.providers().list().await.unwrap().len(), 1);
    assert!(crate::ops::providers::cli::entry("nobody", None).is_err());
}
