//! The crate map: a table per layer in the order of the page's layers table, each member of
//! the manifest linked to its front door with its first sentence and its category; and what
//! stops it (a layer the page does not name, a crate without a front door or a category).

use super::walked;
use crate::map::crates;
use crate::rules::CrateMap;
use crate::taxonomy::Taxonomy;
use crate::taxonomy::tests::SMALL;

const PAGE: &str = "\
# Architecture

| Layer | Holds |
|---|---|
| `platform/` | contracts |
| `engine/` | the product |

## The crates

<!-- bebop:generated begin: from the manifest -->
- stale
<!-- bebop:generated end -->

After.
";

fn spec() -> CrateMap {
    CrateMap {
        page: "docs/architecture.md".to_owned(),
        manifest: "Cargo.toml".to_owned(),
    }
}

/// The small taxonomy, the engine category governing the kernel and the platform too.
fn taxonomy() -> String {
    SMALL.replace(
        "code = [\"engine/hub/src/api\"]",
        "code = [\"engine/hub/src/api\", \"engine/kernel\", \"platform\"]",
    )
}

#[test]
fn each_crate_is_listed_by_layer_with_its_front_door_sentence_and_category() {
    let taxonomy_text = taxonomy();
    let (_dir, tree) = walked(&[
        (".ai/taxonomy.toml", &taxonomy_text),
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"engine/kernel\", \"engine/hub\", \"platform/store\"]\n",
        ),
        (
            "engine/hub/src/lib.rs",
            "//! The hub: it routes | it audits, per\n//! [the plan](../../../docs/plan.md). It owns coordination.\n",
        ),
        ("engine/hub/src/main.rs", "//! Not the front door.\n"),
        (
            "engine/kernel/src/main.rs",
            "//! What every process shares:\n//!\n//! - one\n",
        ),
        ("platform/store/src/lib.rs", "//! The store.\n"),
        ("docs/architecture.md", PAGE),
    ]);
    let taxonomy = Taxonomy::read(&tree, ".ai/taxonomy.toml").unwrap();
    let page = crates::page(&tree, &taxonomy, &spec()).unwrap();
    assert_eq!(page.kept, PAGE);
    let block = "\
<!-- bebop:generated begin: from the manifest -->

### `platform/`

| Crate | What it is | Category |
|---|---|---|
| [`platform/store`](../platform/store/src/lib.rs) | The store. | [Engine](../.ai/engine/README.md) |

### `engine/`

| Crate | What it is | Category |
|---|---|---|
| [`engine/hub`](../engine/hub/src/lib.rs) | The hub: it routes \\| it audits, per [the plan](plan.md). | by folder: [Identity](../.ai/identity/README.md), [Engine](../.ai/engine/README.md) |
| [`engine/kernel`](../engine/kernel/src/main.rs) | What every process shares. | [Engine](../.ai/engine/README.md) |

<!-- bebop:generated end -->

After.
";
    assert!(page.fresh.ends_with(block), "{}", page.fresh);
    assert!(
        page.fresh
            .starts_with("# Architecture\n\n| Layer | Holds |")
    );
}

#[test]
fn a_layer_without_its_row_a_crate_without_a_front_door_or_a_category_stops_the_map() {
    let taxonomy_text = taxonomy();
    let (_dir, tree) = walked(&[
        (".ai/taxonomy.toml", &taxonomy_text),
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"runtime/cli\", \"engine/empty\", \"engine/loose\"]\n",
        ),
        ("runtime/cli/src/main.rs", "//! The binary.\n"),
        ("engine/empty/Cargo.toml", "[package]\n"),
        ("engine/loose/src/lib.rs", "//! Nobody's.\n"),
        ("docs/architecture.md", PAGE),
    ]);
    let taxonomy = Taxonomy::read(&tree, ".ai/taxonomy.toml").unwrap();
    let problems = crates::page(&tree, &taxonomy, &spec()).unwrap_err();
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(
        problems[0].contains("has no row `` | `runtime/` | `` for the crate `runtime/cli`"),
        "{problems:?}"
    );
    assert!(
        problems[1].contains("the crate `engine/empty` has no front door"),
        "{problems:?}"
    );
    assert!(
        problems[2].contains("the crate `engine/loose` belongs to no category"),
        "{problems:?}"
    );
    let (_dir, bare) = walked(&[(".ai/taxonomy.toml", &taxonomy_text)]);
    let missing = crates::page(&bare, &taxonomy, &spec()).unwrap_err();
    assert!(
        missing[0].contains("the crate map's page, is missing"),
        "{missing:?}"
    );
}
