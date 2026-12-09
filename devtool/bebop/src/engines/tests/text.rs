//! The engine that reads what files say: `forbidden_text` finds a text as written, with its
//! line, only in the files the scope holds.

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
