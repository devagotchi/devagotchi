//! Copy and pages: copy carries its own markup and never any HTML of its own, pages are a
//! small strict Markdown, and a page says what the hub counts only where it counts.

use super::*;

#[test]
fn copy_carries_its_markup_and_never_any_html_of_its_own() {
    let site = builtin();
    let ctx = Ctx::new(&site).with("mcp", "https://hub.example.org/mcp");
    assert_eq!(
        ctx.inline("**Bold** and *em*, `code {mcp}` and [a link](/docs)."),
        "<strong>Bold</strong> and <em>em</em>, <code>code https://hub.example.org/mcp</code> \
and <a href=\"/docs\">a link</a>."
    );
    // HTML in copy is text; an entity stays; a bare & is escaped.
    assert_eq!(
        ctx.inline("<script>alert(1)</script> &quot;x&quot; & y"),
        "&lt;script&gt;alert(1)&lt;/script&gt; &quot;x&quot; &amp; y"
    );
    // A value from site.json is text too, wherever it lands.
    assert_eq!(
        ctx.inline("\\{product} is {product}"),
        "{product} is Devagotchi"
    );
    // A link may only go to this hub, an anchor, https or mail.
    let checking = Ctx::checking(&site);
    assert_eq!(checking.inline("[x](javascript:alert(1))"), "x");
    assert_eq!(checking.errors().len(), 1);
    // Tooltips are numbered per page, so every id is unique.
    let ctx = Ctx::new(&site);
    let twice = ctx.inline("{term:mcp} and {term:mcp|the protocol}");
    assert!(twice.contains("id=\"tip-mcp-1\"") && twice.contains("id=\"tip-mcp-2\""));
    assert!(twice.contains(">the protocol<span class=\"tip\""));
}

#[test]
fn pages_are_a_small_strict_markdown() {
    let page = crate::site::Page::parse(
        "---\ntitle: T\nupdated: today\n---\n# Head {product}\n\nOne line\nand the next.\n\n\
- **a** first\n  more of it\n- second\n\n1. one\n2. two\n\n| A | B |\n|---|---|\n| `x` | y |\n\n\
::: nomen\nOnly on Nomen hubs.\n:::\n::: passkeys hosted\nOnly with passkeys.\n:::\n",
    )
    .unwrap();
    assert_eq!(page.title, "T");
    assert_eq!(page.updated, "today");
    let site = builtin();
    let ctx = Ctx::new(&site);
    let html = page.render(&ctx, &["passkeys"]);
    assert_eq!(
        html,
        "<h1>Head Devagotchi</h1><p>One line and the next.</p>\
<ul><li><strong>a</strong> first more of it</li><li>second</li></ul>\
<ol><li>one</li><li>two</li></ol>\
<table><thead><tr><th>A</th><th>B</th></tr></thead><tbody><tr><td><code>x</code></td><td>y</td></tr></tbody></table>\
<p>Only with passkeys.</p>"
    );
    assert!(
        page.render(&ctx, &["nomen"])
            .contains("<p>Only on Nomen hubs.</p>")
    );
    assert!(!page.render(&ctx, &["other"]).contains("Only"));
}

#[test]
fn a_page_says_what_the_hub_counts_only_where_it_counts() {
    let page = crate::site::Page::parse(
        "---\ntitle: T\nupdated: today\n---\n::: analytics\nCounted, {retention_days} days.\n:::\n\n\
::: no-analytics\nNothing counted.\n:::\n\n::: hosted\n::: analytics\nHosted and counted.\n:::\n:::\n",
    )
    .unwrap();
    let site = builtin();
    let ctx = Ctx::new(&site).with("retention_days", "30");
    assert_eq!(
        page.render(&ctx, &["hosted", "analytics"]),
        "<p>Counted, 30 days.</p><p>Hosted and counted.</p>"
    );
    assert_eq!(
        page.render(&ctx, &["hosted", "no-analytics"]),
        "<p>Nothing counted.</p>"
    );
    assert_eq!(
        page.render(&ctx, &["passkeys", "analytics"]),
        "<p>Counted, 30 days.</p>"
    );
    let unknown =
        crate::site::Page::parse("---\ntitle: T\n---\n::: counted\nx\n:::\n").unwrap_err();
    assert!(unknown.contains("analytics, no-analytics"), "{unknown}");
    // The built-in privacy page says exactly what a counting hub counts, and a hub that
    // does not count says it counts nothing.
    let privacy = &site.pages["privacy"];
    let ctx = Ctx::new(&site)
        .with("retention_days", "45")
        .with("updated", privacy.updated.clone());
    let counting = privacy.render(&ctx, &["hosted", "analytics"]);
    for said in [
        "no cookie",
        "no script",
        "<code>utm_source</code>",
        "changes every day",
        "never kept",
        "Global Privacy Control",
        "Do Not Track",
        "45 days",
        "once for each account",
    ] {
        assert!(counting.contains(said), "{said}: {counting}");
    }
    assert!(!counting.contains("no analytics"), "{counting}");
    let quiet = privacy.render(&ctx, &["hosted", "no-analytics"]);
    assert!(quiet.contains("no analytics"), "{quiet}");
    assert!(!quiet.contains("45 days"), "{quiet}");
}
