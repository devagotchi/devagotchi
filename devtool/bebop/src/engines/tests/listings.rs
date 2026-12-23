//! The engines that read what the repository lists: `listed_in` finds a file whose folder is
//! not listed where its kind is (and stops when a listing's file is gone), `table_prefix`
//! finds a table the migrations leave without one of its domain's prefixes, after renames and
//! drops, in the migration that named it.

use std::collections::BTreeMap;

use super::*;
use crate::rules::Listing;

fn listings() -> Check {
    Check::ListedIn {
        listings: vec![
            Listing {
                file: "api/mod.rs".to_owned(),
                text: "crate::{folder}::http::ENDPOINTS".to_owned(),
            },
            Listing {
                file: "codegen/domains.rs".to_owned(),
                text: "\"{folder}\" =>".to_owned(),
            },
        ],
    }
}

#[test]
fn a_file_whose_folder_is_not_listed_is_found_with_the_listing_it_lacks() {
    let check = listings();
    let (_dir, tree) = tree(&[
        (
            "api/mod.rs",
            "(\"shop\", crate::shop::http::ENDPOINTS),\n(\"cart\", crate::cart::http::ENDPOINTS),\n",
        ),
        ("codegen/domains.rs", "\"shop\" => {}\n"),
        ("src/shop/http.rs", ""),
        ("src/cart/http.rs", ""),
        ("src/orders/http.rs", ""),
    ]);
    let scope = scope(&["src/*/http.rs"], &[]);
    let Outcome::Found(found) = run(&check, &tree, &scope).unwrap() else {
        panic!("listed_in finds");
    };
    let files: Vec<&str> = found.iter().map(|f| f.file.as_str()).collect();
    assert_eq!(files, ["src/cart/http.rs", "src/orders/http.rs"]);
    assert_eq!(found[0].var("listing"), Some("codegen/domains.rs"));
    assert_eq!(found[0].var("text"), Some("\"cart\" =>"));
    assert_eq!(
        found[1].var("listing"),
        Some("api/mod.rs"),
        "the first listing it lacks"
    );
    assert_eq!(found[1].var("folder"), Some("orders"));
}

#[test]
fn a_listing_whose_file_is_gone_stops_the_check() {
    let (_dir, tree) = tree(&[("api/mod.rs", ""), ("src/shop/http.rs", "")]);
    let broken = run(&listings(), &tree, &scope(&["src/*/http.rs"], &[])).unwrap_err();
    assert!(
        broken.contains("codegen/domains.rs does not exist"),
        "{broken}"
    );
}

fn prefixes() -> Check {
    Check::TablePrefix {
        prefixes: BTreeMap::from([
            ("shop".to_owned(), vec!["shop_".to_owned()]),
            ("board".to_owned(), vec!["board_".to_owned()]),
        ]),
        page: None,
    }
}

#[test]
fn a_table_without_a_prefix_is_found_where_it_was_named_after_renames_and_drops() {
    let check = prefixes();
    let files = [
        (
            "hub/migrations/0001_first.sql",
            "CREATE TABLE devagotchi.items (id TEXT);\nCREATE TABLE IF NOT EXISTS devagotchi.\"carts\" (id TEXT);\ncreate table devagotchi.shop_orders (id TEXT);\nCREATE TABLE devagotchi.gone (id TEXT);\n",
        ),
        (
            "hub/migrations/0002_rename.sql",
            "ALTER TABLE devagotchi.items RENAME TO shop_items;\nDROP TABLE IF EXISTS devagotchi.gone;\n",
        ),
        (
            "board/migrations/0001_board.sql",
            "CREATE TABLE board_tickets (id TEXT);\nCREATE TABLE leases (id TEXT);\n",
        ),
        (
            "hub/migrations/0003_loop.sql",
            "CREATE TABLE devagotchi.claims (id TEXT);\nCREATE TABLE devagotchi.notes (id TEXT);\nDO $$\nBEGIN\n  FOREACH pair SLICE 1 IN ARRAY ARRAY[\n    ['claims', 'shop_claims'], ['notes', 'notes']\n  ] LOOP\n      EXECUTE format('ALTER TABLE devagotchi.%I RENAME TO %I', pair[1], pair[2]);\n      EXECUTE format('ALTER INDEX devagotchi.%I RENAME TO %I', pair[1], pair[2]);\n  END LOOP;\nEND $$;\n",
        ),
        ("hub/migrations/README.md", "CREATE TABLE not_sql_at_all\n"),
    ];
    assert_eq!(
        found(&check, &files),
        [
            "board/migrations/0001_board.sql",
            "hub/migrations/0001_first.sql",
            "hub/migrations/0003_loop.sql"
        ],
        "leases, carts and notes; items and claims were renamed into their domain, gone dropped"
    );
    let notes = finding(&check, &files, "hub/migrations/0003_loop.sql");
    assert_eq!(
        notes.var("table"),
        Some("notes"),
        "a pair that keeps its name renames nothing"
    );
    let carts = finding(&check, &files, "hub/migrations/0001_first.sql");
    assert_eq!(carts.var("table"), Some("carts"));
    assert_eq!(carts.var("prefixes"), Some("board: board_; shop: shop_"));
}
