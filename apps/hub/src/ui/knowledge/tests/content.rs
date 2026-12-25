use crate::ui::knowledge::{model::DOMAINS, service};

#[test]
fn every_domain_an_entry_may_name_is_a_folder_of_the_hub() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let categories: Vec<_> = std::fs::read_dir(&src)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join("mod.rs").is_file())
        .collect();
    for domain in DOMAINS {
        let is_category = src.join(domain).join("mod.rs").is_file();
        let homes = categories
            .iter()
            .filter(|category| category.join(domain).join("mod.rs").is_file())
            .count();
        assert!(
            is_category || homes == 1,
            "knowledge names `{domain}`, which is neither a category (apps/hub/src/{domain}/) nor \
             one domain of one ({homes} found): entries are grouped by the code's own folders"
        );
    }
}

#[test]
fn the_built_in_knowledge_checks_out_and_covers_each_kind() {
    let site = crate::site::builtin();
    service::check(&site.knowledge).unwrap();
    let answer = service::answer(&site.knowledge);
    for kind in ["term", "drop", "did_you_know"] {
        assert!(
            answer
                .entries
                .iter()
                .any(|e| serde_json::to_value(e.kind).unwrap() == kind),
            "the built-in site has no {kind}"
        );
    }
}

#[test]
fn the_built_in_entries_name_no_brand_so_a_white_labelled_site_shows_none() {
    let site = crate::site::tests::neutral();
    for entry in service::answer(&site.knowledge).entries {
        let words = format!("{}\n{}", entry.title.unwrap_or_default(), entry.text);
        crate::site::tests::assert_no_brand(&format!("knowledge {}", entry.id), &words);
    }
}

#[test]
fn a_site_adds_and_replaces_entries_one_by_one_by_id() {
    let dir = neutral_copy();
    std::fs::write(
        dir.path().join("content/knowledge.json"),
        serde_json::json!({ "entries": {
            "machines.machine.term": { "kind": "term", "title": "Box", "text": "One of your computers." },
            "ops.audit.term": { "kind": "term", "title": "Audit", "text": "The record of every call." }
        }})
        .to_string(),
    )
    .unwrap();
    let site = crate::site::Site::load(dir.path()).unwrap();
    let entries = &site.knowledge.entries;
    assert_eq!(
        entries["machines.machine.term"].title.as_deref(),
        Some("Box"),
        "replaced"
    );
    assert!(entries.contains_key("ops.audit.term"), "added");
    assert!(
        entries.contains_key("agenticff.lease.one-owner"),
        "the built-in ones stay"
    );
}

#[test]
fn a_bad_entry_stops_the_site_with_its_id_and_why() {
    let dir = neutral_copy();
    std::fs::write(
        dir.path().join("content/knowledge.json"),
        r#"{ "entries": { "ops.calls.fact": { "kind": "did_you_know", "text": "Unsourced." } } }"#,
    )
    .unwrap();
    let why = crate::site::Site::load(dir.path()).unwrap_err();
    assert!(
        why.contains("content/knowledge.json ops.calls.fact") && why.contains("cites its source"),
        "{why}"
    );
}

/// The neutral test site, copied so a test can add to it.
fn neutral_copy() -> tempfile::TempDir {
    fn copy(from: &std::path::Path, to: &std::path::Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    let dir = tempfile::tempdir().unwrap();
    copy(&crate::site::tests::neutral_dir(), dir.path());
    dir
}
