//! The structured-data check, on heads written by hand and on the landing page's as the built-in
//! site writes it: what passes, what is missing, what could be richer, and what is unreadable.

use serde_json::json;

use super::service::{absent, check};
use crate::site::{Front, builtin, discovery};

fn head_of(blocks: &[serde_json::Value]) -> String {
    blocks
        .iter()
        .map(|block| format!("<script type=\"application/ld+json\">{block}</script>"))
        .collect()
}

#[test]
fn the_landing_page_of_the_built_in_site_carries_everything_a_search_engine_must_read() {
    let site = builtin();
    let url = "https://hub.example";
    let meta = discovery::Meta {
        json_ld: discovery::landing_json_ld(&site, Front::Hosted, url, &format!("{url}/mcp")),
        ..discovery::Meta::default()
    };
    let checked = check(&discovery::head(&site, url, &meta));
    assert!(checked.unreadable.is_empty(), "{checked:?}");
    let kinds: Vec<&str> = checked
        .found
        .iter()
        .map(|data| data.kind.as_str())
        .collect();
    assert_eq!(
        kinds,
        [
            "SoftwareApplication",
            "HowTo",
            "FAQPage",
            "WebSite",
            "Organization"
        ]
    );
    for data in &checked.found {
        assert!(data.missing.is_empty(), "{data:?}");
    }
    assert!(absent(&checked.found, &["WebSite", "Organization"]).is_empty());
    // No ratings on the built-in site: a richer result would want them.
    assert_eq!(checked.found[0].recommended, ["aggregateRating or review"]);
}

#[test]
fn what_a_block_lacks_is_named_and_a_block_that_does_not_read_is_said_so() {
    let head = head_of(&[
        json!({ "@context": "https://schema.org", "@type": "Organization", "name": "Acme" }),
        json!({ "@context": "https://schema.org", "@type": "WebSite", "name": "", "url": "https://a.example/" }),
        json!({ "@type": "HowTo", "name": "No context" }),
        json!({ "@context": "https://schema.org", "name": "No type" }),
    ]) + "<script type=\"application/ld+json\">{not json</script>";
    let checked = check(&head);
    assert_eq!(checked.found.len(), 2, "{checked:?}");
    assert_eq!(checked.found[0].kind, "Organization");
    assert_eq!(checked.found[0].missing, ["url"]);
    assert_eq!(checked.found[0].recommended, ["logo"]);
    // An empty name is no name.
    assert_eq!(checked.found[1].missing, ["name"]);
    assert_eq!(checked.unreadable.len(), 3, "{checked:?}");
    assert!(checked.unreadable[0].contains("schema.org"));
    assert!(checked.unreadable[1].contains("type"));
    assert!(checked.unreadable[2].contains("not JSON"));
    assert_eq!(
        absent(&checked.found, &["WebSite", "Organization", "FAQPage"]),
        ["FAQPage"]
    );
}

#[test]
fn a_head_with_no_structured_data_has_nothing_to_find() {
    let checked = check("<meta name=\"description\" content=\"x\">");
    assert!(checked.found.is_empty() && checked.unreadable.is_empty());
}
