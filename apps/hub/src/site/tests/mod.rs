//! The site (`site.rs`): the built-in one checks out and says what the hub always said; a
//! neutral site (`tests/fixtures/neutral-site`) names nothing of the built-in one anywhere;
//! a directory that does not check out stops the start and says what and where; copy can
//! never add markup of its own.

use std::path::{Path, PathBuf};

use super::{
    Ctx, Front, Site, builtin,
    markdown::{DOC_FRONTS, SWITCHES},
    web::landing,
};

mod copy;
mod directory;
mod refusals;

/// What the neutral site must never show.
pub(crate) const BRANDS: [&str; 3] = ["Devagotchi", "devagotchi.com", "AngryVibes"];

pub(crate) fn neutral_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/neutral-site")
        .canonicalize()
        .expect("tests/fixtures/neutral-site")
}

pub(crate) fn neutral() -> Site {
    Site::load(&neutral_dir()).expect("the neutral site checks out")
}

pub(crate) fn assert_no_brand(what: &str, text: &str) {
    for brand in BRANDS {
        assert!(!text.contains(brand), "{what} names {brand}:\n{text}");
    }
}

/// Every surface a site draws, as text.
fn everything(site: &Site) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for front in [
        Front::Unclaimed,
        Front::Passkeys,
        Front::Nomen,
        Front::Hosted,
    ] {
        let ctx = Ctx::new(site);
        let (title, body) = landing::render(
            site,
            &ctx,
            front,
            &crate::site::web::landing::Door::from(if front == Front::Hosted {
                crate::commercial::tenancy::access::Admission::Open
            } else {
                crate::commercial::tenancy::access::Admission::Nobody
            }),
            "https://hub.example.org",
            "https://hub.example.org/mcp",
        );
        out.push((
            format!("landing {}", front.key()),
            format!("{title}\n{body}"),
        ));
    }
    for (name, page) in &site.pages {
        for front in DOC_FRONTS {
            for switch in SWITCHES {
                let ctx = Ctx::new(site)
                    .with("mcp", "https://hub.example.org/mcp")
                    .with("updated", page.updated.clone())
                    .with("retention_days", "90");
                out.push((
                    format!("{name} ({front}, {switch})"),
                    format!("{}\n{}", page.title, page.render(&ctx, &[front, switch])),
                ));
            }
        }
    }
    let (subject, body) = site.sign_in_email("https://hub.example.org/auth/email#t");
    out.push(("email".into(), format!("{subject}\n{body}")));
    let (title, steps) = site.welcome("https://hub.example.org");
    out.push(("welcome".into(), format!("{title}\n{steps}")));
    // What early access and plans say: to an AI, on the account page, in the email.
    let access = &site.messages.access;
    out.push((
        "access".into(),
        format!(
            "{}\n{}\n{}\n{}\n{}",
            site.waiting_message("1 January 2026", "https://hub.example.org/account"),
            access.waiting_title,
            Ctx::new(site)
                .with("since", "x")
                .inline(&access.account_waiting),
            Ctx::new(site)
                .with("since", "x")
                .with("plan", "y")
                .inline(&access.account_admitted),
            access.limit_title,
        ),
    ));
    if let Some(plan) = site.default_plan() {
        out.push((
            "limit".into(),
            site.limit_message(plan, "projects", 1, 1, "https://hub.example.org"),
        ));
    }
    let (subject, body) = site.admitted_email("https://hub.example.org/account");
    out.push(("admitted email".into(), format!("{subject}\n{body}")));
    let info = site.mcp_info();
    out.push((
        "mcp".into(),
        format!(
            "{} {:?}\n{}",
            info.name,
            info.title,
            site.mcp_instructions("https://hub.example.org")
        ),
    ));
    // What search engines and AI agents read (`discovery.rs`).
    let url = "https://hub.example.org";
    for kind in DOC_FRONTS {
        out.push((
            format!("llms.txt ({kind})"),
            super::discovery::llms_txt(site, url, &format!("{url}/mcp"), kind),
        ));
        for switch in SWITCHES {
            out.push((
                format!("llms-full.txt ({kind}, {switch})"),
                super::discovery::llms_full_txt(site, url, &format!("{url}/mcp"), kind, switch, 90),
            ));
        }
    }
    out.push(("robots.txt".into(), super::discovery::robots_txt(site, url)));
    out.push((
        "sitemap.xml".into(),
        super::discovery::sitemap_xml(&super::discovery::sitemap(
            site,
            url,
            true,
            &[],
            &Default::default(),
        )),
    ));
    for front in [
        Front::Unclaimed,
        Front::Passkeys,
        Front::Nomen,
        Front::Hosted,
    ] {
        let meta = super::discovery::Meta {
            path: "/".into(),
            title: super::discovery::whole_title(site, &site.info.product.tagline),
            json_ld: super::discovery::landing_json_ld(site, front, url, &format!("{url}/mcp")),
            ..super::discovery::Meta::default()
        };
        out.push((
            format!("landing head ({})", front.key()),
            super::discovery::head(site, url, &meta),
        ));
    }
    out.push(("manifest".into(), site.manifest()));
    out.push(("stylesheet".into(), site.stylesheet().to_string()));
    for asset in site.assets.values().filter(|a| a.extension() == "svg") {
        out.push((asset.name.clone(), asset.text()));
    }
    out
}

#[test]
fn the_built_in_site_checks_out_and_says_what_the_hub_always_said() {
    let site = builtin();
    assert!(site.dir.is_none());
    assert_eq!(site.name(), "Devagotchi");
    assert_eq!(site.info.operator.name, "AngryVibes LLC");
    assert_eq!(site.mcp_info().name, "devagotchi-hub");
    assert!(site.mcp_info().title.is_none());
    assert!(
        site.mcp_instructions("https://hub.example.org")
            .starts_with("Devagotchi gives you the user's own machines (servers, PCs and devspaces) through this hub at https://hub.example.org. Docs: https://hub.example.org/docs; for AI agents: https://hub.example.org/llms.txt.")
    );
    assert_eq!(site.hosted_hub(), None);
    let (subject, body) = site.sign_in_email("https://hub.example.org/auth/email#t");
    assert_eq!(subject, "Your Devagotchi sign-in link");
    assert!(body.starts_with(
        "Open this link to sign in to Devagotchi:\n\nhttps://hub.example.org/auth/email#t\n\n"
    ));
    // The Plans section is there for the operator to turn on: the Free plan only, no price
    // anyone made up, and off.
    let plans: Vec<&str> = site.info.plans.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(plans, ["Free"]);
    assert_eq!(site.info.plans[0].price, "Free");
    assert!(
        site.info
            .landing
            .sections
            .iter()
            .any(|s| s.id == "plans" && !s.on)
    );
    let ctx = Ctx::new(&site);
    let (_, page) = landing::render(
        &site,
        &ctx,
        Front::Passkeys,
        &crate::commercial::tenancy::access::Admission::Nobody.into(),
        "https://hub.example.org",
        "https://hub.example.org/mcp",
    );
    assert!(!page.contains("id=\"plans\""));
    // Every asset it names is served under its hash; nothing else is.
    let names: Vec<&str> = site.assets.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "badge-96.png",
            "diagram.svg",
            "icon-192.png",
            "icon-512.png",
            "icon-maskable-512.png",
            "icon.svg",
            "logo.svg",
            "pet.svg",
            "preview.png"
        ]
    );
    for asset in site.assets.values() {
        assert_eq!(
            asset.url(),
            format!("/assets/{}?v={}", asset.name, asset.version)
        );
    }
}

#[test]
fn a_neutral_site_names_nothing_of_the_built_in_one_anywhere() {
    let site = neutral();
    for (what, text) in everything(&site) {
        assert_no_brand(&what, &text);
    }
    // And it is its own: its name, its operator, its links and its sign-in label.
    let ctx = Ctx::new(&site);
    // A hub that takes strangers onto its waiting list (its note shows).
    let (title, page) = landing::render(
        &site,
        &ctx,
        Front::Nomen,
        &crate::commercial::tenancy::access::Admission::WaitingList.into(),
        "https://hub.example.org",
        "https://hub.example.org/mcp",
    );
    assert_eq!(title, "A relay between your assistant and your computers");
    assert!(page.contains("Log in with Example ID"), "{page}");
    assert!(page.contains("Run by Example Operator Ltd."), "{page}");
    assert!(
        page.contains("href=\"https://git.example.org/lumen\""),
        "{page}"
    );
    // Its own section, its plans and services, in the order site.json gives.
    let at = |needle: &str| page.find(needle).unwrap_or_else(|| panic!("{needle}"));
    assert!(at("id=\"how\"") < at("id=\"plans\""));
    assert!(at("id=\"plans\"") < at("id=\"services\""));
    assert!(at("id=\"services\"") < at("id=\"why\""));
    assert!(at("id=\"why\"") < at("id=\"features\""));
    assert!(!page.contains("id=\"compare\""), "compare is off");
    assert!(page.contains("<h2 id=\"why-title\">Why Lumen Relay</h2>"));
    assert!(page.contains("<li>2 computers</li>") && page.contains("<li>Every project</li>"));
    assert!(page.contains("<p class=\"price\">Ask us</p>"));
    assert!(page.contains("Sign-up opens in waves."));
    assert!(page.contains("<a href=\"https://relay.lumen.example.org\">Open it</a>"));
    // The rail and its view timelines follow the sections that show.
    for id in [
        "top", "how", "plans", "services", "why", "features", "connect",
    ] {
        assert!(page.contains(&format!("<a href=\"#{id}\">")), "{id}");
        assert!(
            site.stylesheet().contains(&format!(
                "#{id} {{ view-timeline: --p-{id} block, --page block; }}"
            )),
            "{id}"
        );
    }
    assert!(!site.stylesheet().contains("--p-compare"));
    // No video: no Watch it set up and no popup for it.
    assert!(!page.contains("<video") && !page.contains("m-watch"));
    // Its MCP display.
    assert_eq!(site.mcp_info().name, "lumen-relay");
    assert_eq!(site.mcp_info().title.as_deref(), Some("Lumen Relay"));
    // Only the assets it names are served: none of the built-in ones.
    let names: Vec<&String> = site.assets.keys().collect();
    let mut named: Vec<&String> = site.info.assets.all().collect();
    named.sort();
    assert_eq!(names, named);
    assert!(
        !names
            .iter()
            .any(|name| ["pet.svg", "preview.png"].contains(&name.as_str()))
    );
}

/// A site made from the neutral one, changed by `edit`, that checks out.
pub(crate) fn neutral_with(edit: impl FnOnce(&Path)) -> Site {
    let (_dir, loaded) = variant(edit);
    loaded.expect("the edited neutral site checks out")
}

#[test]
fn plans_say_which_one_a_tenant_starts_on_and_what_each_holds() {
    use super::Cap;
    // The neutral site: two plans, none marked default.
    let site = neutral();
    assert_eq!(site.default_plan().unwrap().id, "free", "the first plan");
    let team = site.plan("team").unwrap();
    assert_eq!(team.cap("projects"), Cap::Unlimited);
    assert_eq!(team.cap("clients"), Cap::AtMost(10));
    assert_eq!(team.cap("machines"), Cap::Unset);
    // Marked default: that one, whatever its place.
    let site = neutral_with(|d| {
        edit_json(&d.join("site.json"), |v| {
            v["plans"][1]["default"] = true.into()
        })
    });
    assert_eq!(site.default_plan().unwrap().id, "team");
    // A plan id the site no longer lists reads as the default plan, and says it fell back.
    let (plan, fell_back) = site.plan_for(Some("gone"));
    assert_eq!((plan.unwrap().id.as_str(), fell_back), ("team", true));
    let (plan, fell_back) = site.plan_for(Some("free"));
    assert_eq!((plan.unwrap().id.as_str(), fell_back), ("free", false));
    let (plan, fell_back) = site.plan_for(None);
    assert_eq!((plan.unwrap().id.as_str(), fell_back), ("team", false));
    // No plans: nothing holds a tenant.
    let none =
        neutral_with(|d| edit_json(&d.join("site.json"), |v| v["plans"] = serde_json::json!([])));
    assert!(none.default_plan().is_none() && none.plan_for(Some("free")).0.is_none());
    // The limit message in the site's words: the plan, the limit, the count, the plans.
    let message = neutral().limit_message(
        neutral().plan("free").unwrap(),
        "machines",
        2,
        2,
        "https://hub.example.org/",
    );
    assert!(
        message.contains("Starter")
            && message.contains("2 computers")
            && message.contains("https://hub.example.org/#plans"),
        "{message}"
    );
    // links.plans, when the site names one, is where it points instead.
    let linked = neutral_with(|d| {
        edit_json(&d.join("site.json"), |v| {
            v["links"]["plans"] = "https://lumen.example.org/pricing".into()
        })
    });
    assert_eq!(
        linked.plans_url("https://hub.example.org"),
        "https://lumen.example.org/pricing"
    );
    // Words an earlier site gave a limit the hub no longer counts still load, unused.
    let older = neutral_with(|d| {
        edit_json(&d.join("content/landing.json"), |v| {
            v["plans"]["limits"]["idle_days"] = serde_json::json!({
                "one": "{n} day", "other": "{n} days", "unlimited": "Forever"
            })
        })
    });
    assert!(older.landing.plans.limits.contains_key("idle_days"));
}

#[test]
fn tokens_and_messages_give_only_what_they_change() {
    let site = neutral();
    let css = site.stylesheet();
    // Its accent and one radius; every other token is the built-in one.
    assert!(css.contains("--accent: #7a3cff;"), "{css}");
    assert!(css.contains("--radius-m: 4px;"));
    assert!(css.contains("--bg: #ecf4e2;"));
    assert!(css.contains("--radius-l: 12px;"));
    assert_eq!(site.theme_color(), "#7a3cff");
    // Its email; the page footer it left out is the built-in one, in its words.
    assert_eq!(site.sign_in_email("L").0, "Your Lumen Relay link");
    assert!(
        site.messages
            .page_footer
            .starts_with("Last updated {updated}.")
    );
    assert!(!site.has_fonts());
}

/// A site directory made from the neutral one, changed by `edit`.
pub(super) fn variant(edit: impl FnOnce(&Path)) -> (tempfile::TempDir, Result<Site, String>) {
    let dir = tempfile::tempdir().unwrap();
    copy(&neutral_dir(), dir.path());
    edit(dir.path());
    let loaded = Site::load(dir.path());
    (dir, loaded)
}

pub(crate) fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

pub(super) fn edit_json(path: &Path, change: impl FnOnce(&mut serde_json::Value)) {
    let mut value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    change(&mut value);
    std::fs::write(path, value.to_string()).unwrap();
}
