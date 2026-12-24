//! A copied text's links, made again from where it is copied to: from a folder to a path, up
//! to the root and down, and every relative link of a document outside code, its fragment
//! kept; and a generated block filled with nothing else changed.

use crate::map::page::{fill, rebase, relative, through_root};

#[test]
fn a_path_is_made_from_a_folder_or_through_the_root() {
    assert_eq!(relative("docs", ".ai/ui/README.md"), "../.ai/ui/README.md");
    assert_eq!(relative(".ai/ui", ".ai/ui/plans"), "plans");
    assert_eq!(relative(".ai/ui", ".ai/ui"), ".");
    assert_eq!(
        through_root(3, ".claude/settings.json"),
        "../../../.claude/settings.json",
        "through the root, so the same text resolves from `.agents/skills/<name>/` too"
    );
    assert_eq!(through_root(3, ""), "../../..");
}

#[test]
fn every_link_outside_code_is_made_from_the_new_folder() {
    let text = "\
# A pattern

See [the taxonomy](../../taxonomy.toml#kinds) and [MADR](https://adr.github.io/madr/), \
[a heading](#its-file), `[in code](../../poam.md)` and [the card](../README.md).

```markdown
[in a fence](../../poam.md)
```
";
    let made = rebase(".ai/process/patterns/decision-record.md", text, &|to| {
        through_root(3, to)
    });
    assert_eq!(
        made,
        "\
# A pattern

See [the taxonomy](../../../.ai/taxonomy.toml#kinds) and [MADR](https://adr.github.io/madr/), \
[a heading](#its-file), `[in code](../../poam.md)` and [the card](../../../.ai/process/README.md).

```markdown
[in a fence](../../poam.md)
```
"
    );
}

#[test]
fn a_block_is_filled_and_nothing_outside_it_changes() {
    let text = "# A page\n\nIn its words.\n\n<!-- bebop:generated begin: x -->\nold\n<!-- bebop:generated end -->\n\nAfter.\n";
    let filled = fill(
        "page.md",
        text,
        &[String::new(), "new".to_owned(), String::new()],
    )
    .unwrap();
    assert_eq!(
        filled,
        "# A page\n\nIn its words.\n\n<!-- bebop:generated begin: x -->\n\nnew\n<!-- bebop:generated end -->\n\nAfter.\n"
    );
    let problem = fill("page.md", "# No block\n", &[]).unwrap_err();
    assert!(
        problem.starts_with("page.md has no generated block"),
        "{problem}"
    );
}
