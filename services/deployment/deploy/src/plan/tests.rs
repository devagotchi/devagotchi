use std::collections::BTreeMap;

use super::{
    Plan, When,
    command::{self, SUDO_CHECK},
    links::{self, Context, ProviderCatalog},
    when,
};

fn inputs(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// A small plan in the runbook's shape, for what the built-in one does not show alone.
fn plan(steps: &str) -> Result<Plan, super::PlanError> {
    Plan::read(&format!(
        r#"{{"schema": "devagotchi.setup/v1", "inputs": [
            {{"id": "server", "class": "ask"}}, {{"id": "ssh_user", "class": "ask"}},
            {{"id": "domain", "class": "ask"}}, {{"id": "token", "class": "page", "secret": true}}
        ], "steps": [{steps}]}}"#
    ))
}

#[test]
fn the_plan_this_build_carries_reads_and_each_of_its_steps_is_drawable() {
    let plan = Plan::built_in().expect("deploy/setup.json reads in the shape this build reads");
    assert!(!plan.steps.is_empty());
    for step in &plan.steps {
        assert!(!step.title.trim().is_empty(), "{} has no title", step.id);
        if step.run.is_some() {
            assert!(step.place.is_some(), "{} runs with no where", step.id);
        }
    }
    let install = plan.step("install").expect("the plan installs");
    assert!(install.show_first, "the install is shown before it runs");
    assert_eq!(install.upload.as_deref(), Some("deploy/compose"));
    assert!(install.produces.iter().any(|p| p == "claim_url"));
}

#[test]
fn a_step_with_a_command_and_no_where_is_refused_by_name() {
    let error = plan(r#"{"id": "x", "kind": "ai", "title": "X", "run": "true"}"#).unwrap_err();
    assert!(
        error.0.contains("\"x\"") && error.0.contains("where"),
        "{error}"
    );
    let error = plan(r#"{"id": "y", "kind": "ai", "title": "Y", "check": "true"}"#).unwrap_err();
    assert!(error.0.contains("check_where"), "{error}");
    let error = plan(r#"{"id": "z", "kind": "ai", "title": "Z", "run": "a", "where": "server", "upload": "engine"}"#)
        .unwrap_err();
    assert!(error.0.contains("does not carry"), "{error}");
}

#[test]
fn a_step_on_the_server_is_one_ssh_whose_line_quotes_every_value() {
    let plan = plan(
        r#"{"id": "s", "kind": "ai", "title": "S", "where": "server", "run": "echo {domain}"}"#,
    )
    .unwrap();
    let known = inputs(&[
        ("server", "203.0.113.5"),
        ("ssh_user", "deploy"),
        ("domain", "a b'; rm -rf /"),
    ]);
    let made = command::commands(&plan.steps[0], None, &known, "r1", 1, None).unwrap();
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].program, "ssh");
    assert_eq!(made[0].args[..6], command::SSH_OPTIONS.map(str::to_string));
    assert_eq!(made[0].args[6], "deploy@203.0.113.5");
    assert_eq!(made[0].args[7], r"echo 'a b'\''; rm -rf /'");
}

#[test]
fn an_upload_as_root_copies_first_checks_sudo_and_runs_inside_the_copy() {
    let plan = plan(
        r#"{"id": "i", "kind": "ai", "title": "I", "where": "server", "upload": "deploy/compose",
            "as": "root", "run": "bash install.sh --domain {domain}"}"#,
    )
    .unwrap();
    let known = inputs(&[
        ("server", "h"),
        ("ssh_user", "deploy"),
        ("domain", "example.com"),
    ]);
    let local = std::path::Path::new("/tmp/lay/compose");
    let made = command::commands(&plan.steps[0], None, &known, "r1", 2, Some(local)).unwrap();
    let labels: Vec<&str> = made.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Make the upload's folder",
            "Copy deploy/compose to the server",
            command::VERIFY,
            SUDO_CHECK,
            "Run"
        ]
    );
    assert_eq!(made[1].program, "scp");
    // The copy is checked on the server, file by file, against this build's SHA-256.
    let verify = made[2].args.last().unwrap();
    for (file, hash) in crate::upload::hashes("deploy/compose") {
        assert!(
            verify.contains(&format!("{hash}  {file}")),
            "{file} not checked: {verify}"
        );
    }
    assert!(verify.ends_with("| sha256sum -c -"), "{verify}");
    let remote = command::upload_dir("r1", "i", 2, "deploy/compose");
    assert_eq!(made[1].args.last().unwrap(), &format!("deploy@h:{remote}"));
    assert_eq!(
        made[4].args.last().unwrap(),
        &format!("sudo -n sh -c 'cd {remote} && bash install.sh --domain example.com'")
    );
    // As root already, no sudo at all.
    let root = inputs(&[
        ("server", "h"),
        ("ssh_user", "root"),
        ("domain", "example.com"),
    ]);
    let made = command::commands(&plan.steps[0], None, &root, "r1", 1, Some(local)).unwrap();
    assert!(made.iter().all(|c| c.label != SUDO_CHECK));
}

#[test]
fn a_command_here_runs_with_no_shell_and_refuses_what_only_a_shell_does() {
    assert_eq!(
        command::words("dig +short 'app.{domain}'").unwrap(),
        ["dig", "+short", "app.{domain}"]
    );
    for line in [
        "a | b",
        "a; b",
        "a && b",
        "a > f",
        "echo $HOME",
        "echo \"$(id)\"",
        "ls *",
    ] {
        assert!(command::words(line).is_err(), "{line:?} ran with no shell");
    }
}

#[test]
fn a_placeholder_with_no_value_or_no_name_refuses() {
    let known = inputs(&[("domain", "example.com")]);
    assert!(command::fill("dig {server}", &known, str::to_string).is_err());
    assert!(command::fill("echo {Not-A-Name}", &known, str::to_string).is_err());
    assert_eq!(
        command::fill("app.{domain}", &known, str::to_string).unwrap(),
        "app.example.com"
    );
}

#[test]
fn an_edition_condition_is_decided_and_another_is_the_operators() {
    let known = inputs(&[("edition", "commercial")]);
    assert_eq!(when(Some("edition == commercial"), &known), When::Holds);
    assert_eq!(when(Some("edition != commercial"), &known), When::DoesNot);
    assert_eq!(
        when(Some("edition == commercial"), &BTreeMap::new()),
        When::Unknown
    );
    assert!(matches!(
        when(Some("the domain's DNS is at Cloudflare"), &known),
        When::Ask(_)
    ));
    assert_eq!(when(None, &known), When::Holds);
}

#[test]
fn each_kind_of_link_resolves_or_says_why_not() {
    let plan = Plan::built_in().unwrap();
    let known = inputs(&[
        ("dns_provider", "cloudflare"),
        ("domain", "example.com"),
        ("claim_url", "https://203.0.113.5:8443/claim#c0de"),
    ]);
    let context = Context {
        catalog: &ProviderCatalog,
        setup: &plan.links,
        inputs: &known,
        hub: Some("https://203.0.113.5:8443"),
        repository: "https://github.com/example/repo",
    };
    let spec = |reference: Option<&str>, route: Option<&str>| super::LinkSpec {
        purpose: super::Purpose::Create,
        label: "L".to_string(),
        reference: reference.map(str::to_string),
        route: route.map(str::to_string),
    };
    let cloudflare =
        devagotchi_providers::find(devagotchi_providers::Kind::Dns, "cloudflare").unwrap();
    let made = links::resolve(
        &spec(Some("catalog:dns/{dns_provider}#create"), None),
        &context,
    );
    let want = cloudflare
        .link_url("create")
        .unwrap()
        .replace("{domain}", "example.com");
    assert_eq!(made.url.as_deref(), Some(want.as_str()));
    let made = links::resolve(&spec(Some("input:claim_url"), None), &context);
    assert_eq!(
        made.url.as_deref(),
        Some("https://203.0.113.5:8443/claim#c0de")
    );
    let made = links::resolve(&spec(Some("file:deploy/SETUP.md"), None), &context);
    assert_eq!(
        made.url.as_deref(),
        Some("https://github.com/example/repo/blob/main/deploy/SETUP.md")
    );
    let made = links::resolve(&spec(None, Some("/cloud/settings/providers")), &context);
    assert_eq!(
        made.url.as_deref(),
        Some("https://203.0.113.5:8443/cloud/settings/providers")
    );
    if let Some((id, page)) = plan.links.iter().next() {
        let made = links::resolve(&spec(Some(&format!("setup:{id}")), None), &context);
        assert_eq!(made.url.as_deref(), Some(page.url.as_str()));
    }
    for (reference, why) in [
        ("catalog:dns/cloudflare#no-such-link", "no link"),
        ("catalog:dns/nowhere#create", "no dns entry"),
        ("file:../secrets", "not a file"),
        ("ftp:anything", "not a kind"),
    ] {
        let made = links::resolve(&spec(Some(reference), None), &context);
        assert!(made.url.is_none(), "{reference} made {made:?}");
        assert!(
            made.unavailable.as_deref().is_some_and(|w| w.contains(why)),
            "{reference}: {made:?}"
        );
    }
    let before = Context {
        hub: None,
        ..context
    };
    let made = links::resolve(&spec(None, Some("/cloud/settings/providers")), &before);
    assert!(made.url.is_none() && made.unavailable.is_some());
}

#[test]
fn the_hub_is_the_claim_links_own_address() {
    assert_eq!(
        links::hub_of("https://app.example.com/claim#k").as_deref(),
        Some("https://app.example.com")
    );
    assert_eq!(
        links::hub_of("http://127.0.0.1:18787/claim?c=1").as_deref(),
        Some("http://127.0.0.1:18787")
    );
    assert_eq!(links::hub_of("javascript:alert(1)"), None);
    assert_eq!(links::hub_of("https://user@evil.example/claim"), None);
}

#[test]
fn a_pattern_the_engine_cannot_read_or_a_name_no_input_has_refuses_the_plan() {
    let error = Plan::read(
        r#"{"schema": "devagotchi.setup/v1", "inputs": [
            {"id": "domain", "class": "ask", "pattern": "^(?=.{1,253}$)[a-z.]+$"}], "steps": []}"#,
    )
    .unwrap_err();
    assert!(
        error.0.contains("domain") && error.0.contains("pattern"),
        "{error}"
    );
    let error = plan(
        r#"{"id": "w", "kind": "ai", "title": "W", "where": "server", "run": "true", "produces": ["nobody"]}"#,
    )
    .unwrap_err();
    assert!(error.0.contains("nobody"), "{error}");
    let error = plan(
        r#"{"id": "h", "kind": "ai", "title": "H", "where": "here", "run": "true", "signs_in_as": "ssh_user"}"#,
    )
    .unwrap_err();
    assert!(error.0.contains("signs in as"), "{error}");
}

#[test]
fn a_step_that_signs_in_as_another_input_runs_as_that_user_and_never_as_an_ssh_option() {
    let plan = plan(
        r#"{"id": "p", "kind": "ai", "title": "P", "where": "server", "signs_in_as": "domain", "run": "sudo -n true"}"#,
    )
    .unwrap();
    let known = inputs(&[
        ("server", "203.0.113.5"),
        ("ssh_user", "root"),
        ("domain", "alice"),
    ]);
    let made = command::commands(&plan.steps[0], None, &known, "r1", 1, None).unwrap();
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].args[6], "alice@203.0.113.5");
    let option = inputs(&[("server", "203.0.113.5"), ("domain", "-oProxyCommand=evil")]);
    let error = command::commands(&plan.steps[0], None, &option, "r1", 1, None).unwrap_err();
    assert!(error.0.contains("no user name"), "{error}");
}

#[test]
fn words_for_the_operator_fill_what_the_run_knows_and_leave_the_rest() {
    let known = inputs(&[("admin_user", "alice")]);
    assert_eq!(
        command::fill_known("Sign in as {admin_user} at {server} {", &known),
        "Sign in as alice at {server} {"
    );
}
