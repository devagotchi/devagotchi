//! The engines that read what files say: `forbidden_text` finds a text as written, with its
//! line, only in the files the scope holds; `required_text` finds a file that lacks one of its
//! texts, or holds them out of order.

use super::*;

#[test]
fn a_forbidden_text_is_found_on_its_line_and_nowhere_out_of_scope() {
    let check = Check::ForbiddenText {
        texts: vec!["multi_tenant()".to_owned(), "counts_visits()".to_owned()],
    };
    let files = [
        (
            "identity/web/sign_in.rs",
            "fn a() {}\nfn b(c: &C) -> bool {\n    c.multi_tenant()\n}\n",
        ),
        (
            "identity/web/me.rs",
            "fn a(c: &C) -> bool {\n    c.hosting().is_hosted()\n}\n",
        ),
        ("serve/mod.rs", "let n = config.counts_visits();\n"),
        ("notes.md", "multi_tenant() in prose is no call\n"),
    ];
    assert_eq!(
        found(&check, &files),
        ["identity/web/sign_in.rs", "notes.md", "serve/mod.rs"],
        "every file in this test's scope that holds a text"
    );
    let one = finding(&check, &files, "identity/web/sign_in.rs");
    assert_eq!(one.var("text"), Some("multi_tenant()"));
    assert_eq!(one.var("line"), Some("3"));
    assert_eq!(one.line, Some(3));
}

#[test]
fn a_required_text_missing_or_out_of_order_is_found_once_per_file() {
    let check = Check::RequiredText {
        texts: vec![
            "//! # Owns".to_owned(),
            "//! # Serves".to_owned(),
            "//! # Depends on".to_owned(),
        ],
    };
    let files = [
        (
            "whole/mod.rs",
            "//! # Owns\n//! # Serves\n//! # Depends on\n",
        ),
        ("no_serves/mod.rs", "//! # Owns\n//! # Depends on\n"),
        (
            "swapped/mod.rs",
            "//! # Serves\n//! # Owns\n//! # Depends on\n",
        ),
        ("bare/mod.rs", "mod a;\n"),
    ];
    assert_eq!(
        found(&check, &files),
        ["bare/mod.rs", "no_serves/mod.rs", "swapped/mod.rs"]
    );
    let missing = finding(&check, &files, "no_serves/mod.rs");
    assert_eq!(missing.var("text"), Some("//! # Serves"));
    assert_eq!(missing.var("problem"), Some("missing"));
    let swapped = finding(&check, &files, "swapped/mod.rs");
    assert_eq!(swapped.var("text"), Some("//! # Serves"));
    assert_eq!(swapped.var("problem"), Some("out of order"));
    assert_eq!(
        finding(&check, &files, "bare/mod.rs").var("text"),
        Some("//! # Owns")
    );
}
