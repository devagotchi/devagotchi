//! A new domain from the template: its files with its name and prefix, its `mod` line in name
//! order before the attributes of the module after it, its prefix in rule 8 and in the rule's
//! list, and a refusal, with nothing written, of a bad name or prefix, a domain or module that
//! exists, a prefix that is taken or overlaps one, and a missing anchor.

use std::fs;

use crate::scaffold::*;

const LIB: &str = "//! The hub.\n\npub mod api;\nmod catalog;\n#[cfg(test)]\nmod test_keys;\nmod web;\n\nfn main() {}\n";
const PREFIXES: &str = "id = \"naming.table-prefix\"\n\n[check]\nengine = \"table_prefix\"\npage = \".ai/engine/patterns/layout.md\"\n\n[check.prefixes]\ncatalog = [\"catalog_\"]\nidentity = [\"auth_\", \"oauth_\"]\n\n[guidance]\nfix = \"x\"\n";
/// The template and the layout page, where the taxonomy and the prefix rule above put them.
const TEMPLATE: &str = ".ai/engine/contracts/domain-template";
const LAYOUT: &str = ".ai/engine/patterns/layout.md";
const RULE: &str = "8. **Tables carry their domain.** catalog `catalog_`; input\n   `input_`. Postgres only: no SQLite twin (ADR 0001).\n";

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let put = |path: &str, text: &str| {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    for file in FILES {
        put(
            &format!("{TEMPLATE}/{file}"),
            &format!("//! __Domain__ ({file}): `__domain__`, tables `__prefix__*`.\n"),
        );
    }
    put(TAXONOMY, super::TAXONOMY_TEXT);
    put(&format!("{DOMAINS}/lib.rs"), LIB);
    put(PREFIX_RULE, PREFIXES);
    put(LAYOUT, RULE);
    dir
}

fn text(dir: &tempfile::TempDir, path: &str) -> String {
    fs::read_to_string(dir.path().join(path)).unwrap()
}

#[test]
fn a_new_domain_is_written_from_the_template_and_registered() {
    let dir = repo();
    let said = new_domain(dir.path(), "shop_items", "shop").unwrap();
    assert_eq!(said.len(), FILES.len() + 4, "{said:?}");
    assert_eq!(
        text(&dir, &format!("{DOMAINS}/shop_items/mod.rs")),
        "//! Shop items (mod.rs): `shop_items`, tables `shop_*`.\n"
    );
    assert!(
        dir.path()
            .join(DOMAINS)
            .join("shop_items/tests/mod.rs")
            .is_file()
    );
    assert_eq!(
        text(&dir, &format!("{DOMAINS}/lib.rs")),
        LIB.replace("mod catalog;\n", "mod catalog;\nmod shop_items;\n"),
        "after catalog, before test_keys and its attribute"
    );
    assert_eq!(
        text(&dir, PREFIX_RULE),
        PREFIXES.replace(
            "\"oauth_\"]\n\n",
            "\"oauth_\"]\nshop_items = [\"shop_\"]\n\n"
        )
    );
    assert_eq!(
        text(&dir, LAYOUT),
        RULE.replace(
            "`input_`. Postgres",
            "`input_`; shop_items `shop_`. Postgres"
        )
    );

    let last = repo();
    new_domain(last.path(), "zebra", "zebra_").unwrap();
    assert!(text(&last, &format!("{DOMAINS}/lib.rs")).contains("mod web;\nmod zebra;\n\nfn main"));
}

#[test]
fn a_new_domain_refuses_what_it_cannot_write_straight_and_writes_nothing() {
    let dir = repo();
    for bad in ["Shop", "1shop", "shop-items", "shop__items", "shop_", ""] {
        assert!(new_domain(dir.path(), bad, "shop").is_err(), "{bad:?}");
    }
    assert!(
        new_domain(dir.path(), "shop", "Shop").is_err(),
        "a bad prefix"
    );
    assert!(
        new_domain(dir.path(), "catalog", "other").is_err(),
        "a module that exists"
    );
    assert!(
        new_domain(dir.path(), "shop", "catalog").is_err(),
        "a prefix that is taken"
    );
    assert!(
        new_domain(dir.path(), "oauth_apps", "oauth_apps").is_err(),
        "a prefix inside another domain's"
    );
    assert!(
        new_domain(dir.path(), "identity", "who").is_err(),
        "a domain the list has (its module line is not there yet)"
    );
    fs::create_dir_all(dir.path().join(DOMAINS).join("orders")).unwrap();
    assert!(
        new_domain(dir.path(), "orders", "order").is_err(),
        "a folder that exists"
    );
    fs::write(dir.path().join(LAYOUT), "8. No anchor here.\n").unwrap();
    assert!(
        new_domain(dir.path(), "shop", "shop").is_err(),
        "rule 8's anchor is gone"
    );
    assert!(
        !dir.path().join(DOMAINS).join("shop").exists(),
        "no files on a refusal"
    );
    assert_eq!(
        text(&dir, &format!("{DOMAINS}/lib.rs")),
        LIB,
        "lib.rs unchanged"
    );
    assert_eq!(
        text(&dir, PREFIX_RULE),
        PREFIXES,
        "the prefix list unchanged"
    );
}
