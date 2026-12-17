//! A site that does not check out stops the start, and says what is wrong and where: each
//! case breaks one thing in a copy of the neutral site.

use std::path::Path;

use super::*;

type Edit = Box<dyn FnOnce(&Path)>;

#[test]
fn a_site_that_does_not_check_out_says_what_and_where() {
    let cases: Vec<(Edit, &[&str])> = vec![
        (
            Box::new(|d| std::fs::remove_file(d.join("site.json")).unwrap()),
            &["has no site.json"],
        ),
        (
            Box::new(|d| std::fs::write(d.join("site.json"), "{ not json").unwrap()),
            &["site.json:"],
        ),
        (
            Box::new(|d| edit_json(&d.join("site.json"), |v| v["colour"] = "red".into())),
            &["site.json:", "unknown field `colour`"],
        ),
        (
            Box::new(|d| edit_json(&d.join("site.json"), |v| v["product"]["name"] = "".into())),
            &["site.json product.name"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("site.json"), |v| {
                    v["product"]["domain"] = "https://lumen.example.org/".into()
                })
            }),
            &["site.json product.domain", "a host name"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("site.json"), |v| {
                    v["links"]["source"] = "javascript:alert(1)".into()
                })
            }),
            &["site.json links.source"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("site.json"), |v| {
                    v["landing"]["sections"][0]["id"] = "nowhere".into()
                })
            }),
            &["landing.sections", "nowhere"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("site.json"), |v| {
                    v["plans"][0]["limits"]["seats"] = 3.into()
                })
            }),
            &[
                "plans free.limits.seats",
                "the hub enforces only projects, machines, clients",
            ],
        ),
        (
            // A limit the hub does not count may not be claimed, though it once was.
            Box::new(|d| {
                edit_json(&d.join("site.json"), |v| {
                    v["plans"][0]["limits"]["idle_days"] = 14.into()
                })
            }),
            &["plans free.limits.idle_days", "the hub enforces only"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("site.json"), |v| {
                    v["plans"][0]["default"] = true.into();
                    v["plans"][1]["default"] = true.into();
                })
            }),
            &["site.json plans", "at most one plan is marked"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("content/messages.json"), |v| {
                    v["access"] = serde_json::json!({ "waiting": "Wait for {nobody}" })
                })
            }),
            &[
                "content/messages.json access.waiting",
                "nothing fills {nobody}",
            ],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("site.json"), |v| {
                    v["assets"]["preview"] = "film.png".into()
                })
            }),
            &["assets.preview", "no assets/film.png"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("content/landing.json"), |v| {
                    v["hero"]["title"] = "Hello {nobody}".into()
                })
            }),
            &["content/landing.json", "nothing fills {nobody}"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("content/landing.json"), |v| {
                    v["faq"]["questions"][0]["a"] = "[click](javascript:alert(1))".into()
                })
            }),
            &["content/landing.json", "javascript:alert(1)"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("content/landing.json"), |v| {
                    v["hero"]["note"]["default"] = "{term:nope}".into()
                })
            }),
            &["nothing fills {term:nope}"],
        ),
        (
            Box::new(|d| std::fs::write(d.join("content/terms.md"), "# Terms\n").unwrap()),
            &["content/terms.md", "front matter"],
        ),
        (
            Box::new(|d| {
                std::fs::write(
                    d.join("content/docs.md"),
                    "---\ntitle: Docs\nupdated: x\n---\n::: everyone\nhi\n:::\n",
                )
                .unwrap()
            }),
            &["content/docs.md", "::: everyone"],
        ),
        (
            Box::new(|d| std::fs::write(d.join("content/privacy.markdown"), "x").unwrap()),
            &["content/privacy.markdown"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("tokens.json"), |v| {
                    v["colors"]["acent"] = "red".into()
                })
            }),
            &["tokens.json colors.acent", "no such token"],
        ),
        (
            Box::new(|d| {
                edit_json(&d.join("tokens.json"), |v| {
                    v["colors"]["accent"] = "red; } body { display: none".into()
                })
            }),
            &["tokens.json colors.accent", "not a plain CSS value"],
        ),
        (
            Box::new(|d| {
                std::fs::write(
                    d.join("assets/logo.svg"),
                    "<svg onload=\"alert(1)\"><circle r=\"1\"/></svg>",
                )
                .unwrap()
            }),
            &["assets/logo.svg", "event handlers"],
        ),
        (
            Box::new(|d| {
                std::fs::write(
                    d.join("assets/logo.svg"),
                    "<svg><image href=\"https://elsewhere.example/x.png\"/></svg>",
                )
                .unwrap()
            }),
            &["assets/logo.svg", "never to another file"],
        ),
        (
            Box::new(|d| {
                std::fs::write(
                    d.join("assets/logo.svg"),
                    "<svg><style>circle{fill:red}</style></svg>",
                )
                .unwrap()
            }),
            &["assets/logo.svg", "inline styles"],
        ),
        (
            Box::new(|d| std::fs::write(d.join("assets/page.html"), "<p>hi</p>").unwrap()),
            &["assets/page.html", "an asset is one of"],
        ),
        (
            Box::new(|d| std::fs::write(d.join("assets/hub.css"), "body{}").unwrap()),
            &["assets/hub.css"],
        ),
        (
            Box::new(|d| std::fs::write(d.join("assets/icon.svg"), "not an svg").unwrap()),
            &["assets/icon.svg"],
        ),
    ];
    for (edit, says) in cases {
        let (_dir, loaded) = variant(edit);
        let why = loaded.err().expect("refused");
        for part in says {
            assert!(why.contains(part), "{part:?} not in {why:?}");
        }
    }
    // A relative path, and no directory at all.
    assert!(
        Site::load(Path::new("relative/site"))
            .unwrap_err()
            .contains("not an absolute path")
    );
    assert!(Site::load(Path::new("/nonexistent/site/dir")).is_err());
}
