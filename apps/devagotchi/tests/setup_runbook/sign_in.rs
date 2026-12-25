//! Who the run signs in as (POA&M 320; `deploy/SETUP.md`, "Who I sign in as"): its first step on
//! the server says it, every answer has its branch, signed in as root the admin is made and its
//! own login proven before root's closes, no password is ever typed for the operator, and the
//! system the files recommend is one the preflight takes.

use std::collections::BTreeSet;

use serde_json::Value;

use super::{input, read, runbook, steps};

fn step<'a>(setup: &'a Value, id: &str) -> &'a Value {
    steps(setup)
        .into_iter()
        .find(|step| step["id"] == id)
        .unwrap_or_else(|| panic!("{id} is a step"))
}

fn position(setup: &Value, id: &str) -> usize {
    steps(setup)
        .iter()
        .position(|step| step["id"] == id)
        .unwrap_or_else(|| panic!("{id} is a step"))
}

#[test]
fn the_first_step_on_the_server_says_who_it_signs_in_as_and_each_answer_has_its_branch() {
    let (setup, prose, _) = runbook();
    let first = steps(&setup)
        .into_iter()
        .find(|step| step["where"] == "server")
        .expect("a step on the server");
    assert_eq!(
        first["id"], "server_login",
        "it comes before anything else runs there"
    );
    assert!(
        first["as"].is_null(),
        "it runs as the SSH user, root or not"
    );
    assert!(
        first["produces"]
            .as_array()
            .is_some_and(|p| p.contains(&Value::from("login"))),
        "it says the login"
    );
    let admin = read("deploy/compose/admin.sh");
    let login = input(&setup, "login");
    assert_eq!(login["class"], "derived");
    let choices: BTreeSet<&str> = login["choices"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        choices,
        BTreeSet::from(["root", "sudo", "sudo_password", "no_sudo"])
    );
    for choice in &choices {
        assert!(
            admin.contains(&format!("login={choice}\n"))
                || admin.contains(&format!("login={choice}\r\n")),
            "admin.sh says login={choice}"
        );
        assert!(
            prose.contains(&format!("`{choice}`")),
            "SETUP.md says {choice}"
        );
    }
    // Every step a login decides comes before the preflight, and names a login there is.
    let preflight = position(&setup, "preflight");
    let mut decided = BTreeSet::new();
    for (at, step) in steps(&setup).into_iter().enumerate() {
        let Some(when) = step["when"].as_str() else {
            continue;
        };
        let Some(value) = when.strip_prefix("login == ") else {
            continue;
        };
        assert!(choices.contains(value), "{}: {when}", step["id"]);
        assert!(at < preflight, "{} comes before the preflight", step["id"]);
        decided.insert(value);
    }
    // A user whose sudo asks no password goes straight on: no step of its own.
    assert_eq!(
        decided,
        BTreeSet::from(["root", "sudo_password", "no_sudo"])
    );
}

#[test]
fn signed_in_as_root_the_admin_is_made_and_its_own_login_proven_before_roots_is_closed() {
    let (setup, _, _) = runbook();
    let order: Vec<usize> = ["admin_ask", "admin_make", "admin_login", "root_close"]
        .iter()
        .map(|id| position(&setup, id))
        .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    let admin = read("deploy/compose/admin.sh");
    for (id, mode) in [("admin_make", "make"), ("root_close", "close-root")] {
        let step = step(&setup, id);
        assert_eq!(
            step["show_first"], true,
            "{id} waits for the operator's yes"
        );
        assert_eq!(step["as"], "root");
        assert_eq!(step["upload"], "deploy/compose");
        let run = step["run"].as_str().unwrap();
        assert!(run.starts_with(&format!("bash admin.sh {mode} ")), "{run}");
        assert!(
            admin.contains(&format!("  {mode}) ")),
            "admin.sh takes {mode}"
        );
    }
    // The proof is a new SSH login as the admin itself, asking sudo for root without a password.
    let proof = step(&setup, "admin_login");
    assert_eq!(proof["signs_in_as"], "admin_user");
    assert!(
        proof["as"].is_null(),
        "as the admin, not through the engine's sudo"
    );
    assert!(proof["run"].as_str().unwrap().starts_with("sudo -n true"));
    assert_eq!(proof["expect"], "admin_login={admin_user}");
    for id in ["admin_make", "admin_login", "root_close"] {
        let words = step(&setup, id)["if_it_fails"].as_str().unwrap();
        assert!(
            words.contains("root"),
            "{id} says what happened to root's login"
        );
    }
    // The grant is checked by visudo before it is in place; root's login closes only from the
    // admin's own sudo, checked by sshd -t before the daemon reloads.
    for needed in [
        "visudo -c -f",
        "/etc/sudoers.d/90-devagotchi-",
        "NOPASSWD:ALL",
        "SUDO_USER",
        "sshd -t",
        "/etc/ssh/sshd_config.d/",
        "PermitRootLogin no",
        "PasswordAuthentication no",
        "fact admin ready",
        "fact root_login closed",
    ] {
        assert!(admin.contains(needed), "admin.sh: {needed}");
    }
    // The name's rule is the same here and on the server.
    let rule = input(&setup, "admin_user")["pattern"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        admin.contains(&format!("name_rule='{rule}'")),
        "admin.sh holds {rule}"
    );
    // The server refuses root and a name it has, before anything is made.
    let check = step(&setup, "admin_ask")["check"].as_str().unwrap();
    assert!(check.contains("= root") && check.contains("id -u {admin_user}"));
    assert!(check.contains("/etc/sudoers.d/90-devagotchi-{admin_user}"));
}

#[test]
fn no_step_types_a_password_and_the_operators_fixes_are_checked_with_sudo_n() {
    let (setup, _, _) = runbook();
    for id in ["sudo_password", "no_sudo"] {
        let step = step(&setup, id);
        assert_eq!(step["kind"], "operator", "{id} is the operator's own");
        let runs = step["operator_runs"].as_str().unwrap();
        assert!(
            runs.contains("NOPASSWD:ALL") && runs.contains("visudo -c -f"),
            "{id}"
        );
        assert_eq!(step["check"], "sudo -n true && echo sudo=ok");
        assert!(step["links"].as_array().is_some_and(|l| !l.is_empty()));
    }
    for step in steps(&setup) {
        for key in ["run", "check"] {
            let Some(text) = step[key].as_str() else {
                continue;
            };
            for never in ["sudo -S", "passwd", "--password"] {
                assert!(
                    !text.contains(never),
                    "{}: {key} types a password",
                    step["id"]
                );
            }
        }
    }
}

#[test]
fn the_release_the_files_recommend_is_one_the_preflight_takes_and_an_interim_one_is_warned() {
    let (setup, prose, _) = runbook();
    let preflight = read("deploy/compose/preflight.sh");
    let listed = |name: &str| -> Vec<String> {
        let line = preflight
            .lines()
            .find(|line| line.starts_with(&format!("{name}=\"")))
            .unwrap_or_else(|| panic!("preflight.sh sets {name}"));
        line.split('"')
            .nth(1)
            .unwrap()
            .split_whitespace()
            .map(str::to_string)
            .collect()
    };
    let ubuntu = listed("supported_ubuntu");
    assert_eq!(
        ubuntu.first().map(String::as_str),
        Some("26.04"),
        "26.04 LTS first"
    );
    assert!(listed("supported_debian").contains(&"13".to_string()));
    // Docker's own list, as the runbook's link names it, is the preflight's.
    let label = setup["links"]["docker-ubuntu"]["label"].as_str().unwrap();
    for version in &ubuntu {
        assert!(label.contains(version.as_str()), "{label}: {version}");
    }
    assert!(preflight.contains("fact os_support interim") && preflight.contains("interim release"));
    assert!(preflight.contains("fact os_support no"));
    let cloud_init = read("deploy/cloud-init.yaml");
    for text in [&cloud_init, &prose] {
        assert!(
            text.contains("Ubuntu 26.04 LTS"),
            "it recommends Ubuntu 26.04 LTS"
        );
        assert!(!text.contains("Ubuntu 24.04 LTS cloud image"));
        assert!(
            text.contains("2026-12-24"),
            "with the day Docker's list was read"
        );
    }
    assert!(prose.contains("26.10") && prose.contains("interim"));
}
