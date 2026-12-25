//! The registrars are checked as code: every file on disk is compiled in and reads, sits where its
//! id says, names IANA Registrar IDs no other registrar names, points at a DNS entry that exists
//! (or says whose nameservers its own DNS answers on), links where its nameservers are changed on
//! its own hosts, and says where its facts come from.

use std::collections::BTreeSet;
use std::{fs, path::Path};

use super::*;
use crate::{Kind, find, link_problems};

fn folder() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("registrars")
}

#[test]
fn every_registrar_file_on_disk_is_compiled_in_and_nothing_else() {
    let listed: BTreeSet<String> = REGISTRAR_FILES.iter().map(|(p, _)| p.to_string()).collect();
    let on_disk: BTreeSet<String> = fs::read_dir(folder())
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .inspect(|name| assert!(name.ends_with(".json"), "{name}: only registrars live here"))
        .collect();
    assert_eq!(
        listed, on_disk,
        "registrars/mod.rs lists exactly what is in registrars/"
    );
}

#[test]
fn every_registrar_reads_and_sits_where_its_id_says() {
    for (path, text) in REGISTRAR_FILES {
        let registrar: Registrar =
            serde_json::from_str(text).unwrap_or_else(|error| panic!("{path}: {error}"));
        assert_eq!(registrar.schema, REGISTRAR_SCHEMA, "{path}");
        assert_eq!(format!("{}.json", registrar.id), *path, "{path}");
        let plain = |text: &str| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        };
        assert!(plain(&registrar.id) && plain(&registrar.vendor), "{path}");
        assert!(registrar.website.starts_with("https://"), "{path}");
    }
}

#[test]
fn each_iana_id_names_one_registrar() {
    let mut seen = BTreeSet::new();
    for registrar in registrars() {
        assert!(
            !registrar.iana_ids.is_empty(),
            "{}: no IANA ID",
            registrar.id
        );
        for id in &registrar.iana_ids {
            assert!(
                seen.insert(*id),
                "{}: IANA ID {id} is another's too",
                registrar.id
            );
            assert_eq!(
                registrar_by_iana(*id).map(|found| &found.id),
                Some(&registrar.id)
            );
        }
    }
}

#[test]
fn a_registrar_names_its_dns_entry_or_whose_nameservers_its_own_dns_answers_on() {
    for registrar in registrars() {
        let id = &registrar.id;
        match &registrar.dns {
            Some(dns) => {
                let entry =
                    find(Kind::Dns, dns).unwrap_or_else(|| panic!("{id}: no DNS entry {dns}"));
                assert_eq!(
                    entry.vendor, registrar.vendor,
                    "{id}: its DNS entry is its vendor's"
                );
                assert!(
                    registrar.nameservers.is_empty(),
                    "{id}: its DNS entry names them"
                );
            }
            None => assert!(
                !registrar.nameservers.is_empty(),
                "{id}: a registrar whose DNS has no API names the nameservers it answers on"
            ),
        }
        for pattern in &registrar.nameservers {
            assert!(
                pattern.contains('.')
                    && !pattern.contains("**")
                    && pattern == &pattern.to_ascii_lowercase(),
                "{id}: {pattern}"
            );
        }
    }
}

#[test]
fn every_registrar_links_where_its_nameservers_are_changed_on_its_own_hosts() {
    for registrar in registrars() {
        let id = &registrar.id;
        assert!(
            registrar.links.contains_key(NAMESERVERS_LINK),
            "{id}: links where a domain's nameservers are changed"
        );
        let hosts = registrar.hosts();
        for (link_id, link) in &registrar.links {
            let problems = link_problems(link_id, link, &hosts);
            assert!(problems.is_empty(), "{id}: {problems:?}");
        }
        let v = &registrar.verification;
        assert!(
            v.on.len() == 10 && v.on.as_bytes()[4] == b'-',
            "{id}: {}",
            v.on
        );
        assert!(!v.docs.is_empty(), "{id}: names no source");
        assert!(v.docs.iter().all(|url| url.starts_with("https://")), "{id}");
    }
}

#[test]
fn a_registrar_s_own_dns_is_named_from_its_nameservers_and_no_other_s() {
    for registrar in registrars().iter().filter(|r| !r.nameservers.is_empty()) {
        // A pattern's wildcards made concrete: the name a lookup would answer.
        let concrete = registrar.nameservers[0]
            .replace("*.", "ns1.")
            .replace('*', "7");
        assert_eq!(
            registrar_for_nameservers(&[format!("{concrete}.")]).map(|found| &found.id),
            Some(&registrar.id)
        );
    }
    assert!(registrar_for_nameservers(&["ns1.example.net".into()]).is_none());
}

/// The published schema is the one the types make. To refresh it after changing the types:
/// `DEVAGOTCHI_WRITE_SCHEMA=1 cargo test -p devagotchi-providers`.
#[test]
fn the_published_registrar_schema_is_the_one_the_types_make() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../platform/contracts/schemas/registrar.v1.schema.json");
    let made = format!(
        "{}\n",
        serde_json::to_string_pretty(&registrar_schema()).unwrap()
    );
    if std::env::var_os("DEVAGOTCHI_WRITE_SCHEMA").is_some() {
        fs::write(&path, &made).unwrap();
    }
    let published = fs::read_to_string(&path)
        .expect("platform/contracts/schemas/registrar.v1.schema.json")
        .replace("\r\n", "\n");
    assert_eq!(published, made);
}
