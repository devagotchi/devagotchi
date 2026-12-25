//! The VM made for the AI (`deploy/cloud-init.yaml`; POA&M 248) holds only what the install line
//! needs, and opens only 22, 80 and 443; the preflight (`deploy/compose/preflight.sh`) is in the
//! folder its step uploads and prints the line its step expects. The file's YAML is parsed by
//! cloud-init's own schema check and by a YAML parser in the gates; this reads its shape as text,
//! as no YAML crate is a dependency here.

use std::collections::BTreeSet;

use super::{input, read, runbook, steps, support};

/// The top-level keys the file may hold: the user, Docker, the firewall, updates, the host name.
const KEYS: [&str; 11] = [
    "hostname",
    "preserve_hostname",
    "groups",
    "users",
    "ssh_pwauth",
    "disable_root",
    "package_update",
    "package_upgrade",
    "packages",
    "write_files",
    "runcmd",
];

fn cloud_init() -> String {
    read("deploy/cloud-init.yaml").replace("\r\n", "\n")
}

/// `key: value` at the top level, comments and list items left out.
fn top_level(text: &str) -> Vec<(&str, &str)> {
    text.lines()
        .filter(|line| !line.starts_with([' ', '#', '-']) && !line.is_empty())
        .map(|line| {
            let (key, value) = line.split_once(':').expect("a top-level key: value");
            (key, value.trim())
        })
        .collect()
}

/// The `runcmd` list's items.
fn runcmd(text: &str) -> Vec<&str> {
    text.lines()
        .skip_while(|line| *line != "runcmd:")
        .skip(1)
        .take_while(|line| line.is_empty() || line.starts_with(' '))
        .filter_map(|line| line.trim_start().strip_prefix("- "))
        .collect()
}

#[test]
fn the_cloud_init_file_holds_only_what_the_install_needs() {
    let text = cloud_init();
    assert!(
        text.starts_with("#cloud-config\n"),
        "cloud-init reads a file that starts so"
    );
    assert!(!text.contains('\t'), "YAML takes no tabs");
    let keys: BTreeSet<&str> = top_level(&text).iter().map(|(key, _)| *key).collect();
    let allowed: BTreeSet<&str> = KEYS.into_iter().collect();
    assert_eq!(keys, allowed, "the file holds these keys, and nothing else");
    let value = |wanted: &str| {
        top_level(&text)
            .into_iter()
            .find(|(key, _)| *key == wanted)
            .map(|(_, value)| value.to_string())
            .unwrap()
    };
    assert_eq!(
        value("ssh_pwauth"),
        "false",
        "no password signs in over SSH"
    );
    assert_eq!(value("disable_root"), "true", "root does not sign in");
    for wanted in [
        "  - name: admin",
        "    sudo: \"ALL=(ALL) NOPASSWD:ALL\"",
        "    lock_passwd: true",
        "    ssh_authorized_keys:",
        "  - ufw",
        "  - unattended-upgrades",
        "      APT::Periodic::Unattended-Upgrade \"1\";",
    ] {
        assert!(
            text.lines().any(|line| line == wanted),
            "the file has `{wanted}`"
        );
    }
    // The three lines the operator changes are marked (the admin's name, the key, the host name),
    // and the key is a stand-in, never a real one.
    assert_eq!(text.matches("# CHANGE").count(), 3);
    assert!(text.contains("REPLACE-WITH-YOUR-PUBLIC-KEY"));
    // Nothing names a server: no address of any machine.
    for word in text.split(|c: char| !(c.is_ascii_digit() || c == '.')) {
        let parts: Vec<&str> = word.split('.').collect();
        assert!(
            !(parts.len() == 4 && parts.iter().all(|p| !p.is_empty())),
            "the file names an address: {word}"
        );
    }
}

#[test]
fn the_cloud_init_file_opens_only_22_80_and_443() {
    let text = cloud_init();
    let commands = runcmd(&text);
    let firewall: Vec<&str> = commands
        .iter()
        .copied()
        .filter(|command| command.starts_with("ufw "))
        .collect();
    assert_eq!(
        firewall.first(),
        Some(&"ufw default deny incoming"),
        "everything is closed first"
    );
    assert_eq!(firewall.last(), Some(&"ufw --force enable"));
    let opened: BTreeSet<&str> = firewall
        .iter()
        .filter_map(|command| command.strip_prefix("ufw allow "))
        .map(|rule| rule.split('/').next().unwrap())
        .collect();
    assert_eq!(opened, BTreeSet::from(["22", "80", "443"]));
    for command in &firewall {
        let known = ["ufw default ", "ufw allow ", "ufw --force enable"];
        assert!(
            known.iter().any(|start| command.starts_with(start)),
            "{command}: only defaults, the three ports and enable"
        );
    }
}

#[test]
fn the_cloud_init_file_installs_docker_as_the_installer_does() {
    let text = cloud_init();
    let installer = read("deploy/compose/install.sh");
    let packages = "docker-ce docker-ce-cli containerd.io docker-compose-plugin";
    assert!(installer.contains(packages) && text.contains(packages));
    let key = "https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc";
    assert!(
        text.contains(key),
        "Docker's own repository, signed by its key"
    );
    // The installer's is the same line, with the system's id for `ubuntu`.
    assert!(installer.contains(
        r#""https://download.docker.com/linux/$ID/gpg" -o /etc/apt/keyrings/docker.asc"#
    ));
    assert!(runcmd(&text).contains(&"systemctl enable --now docker"));
}

#[test]
fn the_runbook_points_at_the_vm_file_and_its_user() {
    let (setup, prose, _) = runbook();
    let user = input(&setup, "ssh_user");
    assert!(
        user["links"]
            .as_array()
            .unwrap()
            .iter()
            .any(|link| link["ref"] == "file:deploy/cloud-init.yaml"),
        "ssh_user says where a VM made for this gets its user"
    );
    assert!(prose.contains("`admin`") && prose.contains("cloud-init.yaml"));
    assert!(prose.contains("## A VM made for the AI"));
}

#[test]
fn the_preflight_is_in_the_folder_its_step_uploads_and_prints_what_it_expects() {
    let (setup, prose, _) = runbook();
    let step = steps(&setup)
        .into_iter()
        .find(|step| step["id"] == "preflight")
        .expect("a preflight step");
    assert_eq!(step["kind"], "ai");
    assert_eq!(step["where"], "server");
    let folder = step["upload"].as_str().unwrap();
    let run = step["run"].as_str().unwrap();
    let script = run.split_whitespace().nth(1).unwrap();
    let path = support::workspace_root().join(folder).join(script);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{folder}/{script}"));
    assert!(
        text.starts_with("#!/usr/bin/env bash\n") || text.starts_with("#!/usr/bin/env bash\r\n")
    );
    let expect = step["expect"].as_str().unwrap();
    let (key, value) = expect.split_once('=').unwrap();
    assert!(
        text.contains(&format!("fact {key} {value}")),
        "{script} prints {expect}"
    );
    assert!(
        text.contains("fact preflight missing"),
        "and says when something is missing"
    );
    assert!(run.contains("--edition {edition}") && text.contains("--edition)"));
    // The facts SETUP.md tells the AI it reads are the ones the script prints.
    for fact in [
        "root",
        "arch",
        "os",
        "os_support",
        "docker",
        "compose",
        "firewall",
        "ssh_password_auth",
    ] {
        assert!(
            text.contains(&format!("fact {fact} ")),
            "{script} prints {fact}="
        );
        assert!(
            prose.contains(&format!("`{fact}`")),
            "SETUP.md names {fact}"
        );
    }
    // Every folder a step uploads is one of this repository's.
    for step in steps(&setup) {
        if let Some(folder) = step["upload"].as_str() {
            assert!(support::workspace_root().join(folder).is_dir(), "{folder}");
        }
    }
}
