//! The site's feed and its part of the sitemap. `/feed.xml` is an Atom feed (RFC 4287: the feed's
//! and each entry's id, title and updated; an author on the feed) of everything the site serves,
//! newest first, each entry with its summary and its body as escaped HTML. The sitemap lists each
//! section that has items and each item, with the day it last changed (sitemaps.org).

use super::super::schema::model::Section;
use super::super::schema::service::time_text;
use super::super::service::Entry;
use crate::site::discovery::{site_base, words};
use crate::site::{Ctx, Site};

/// How many entries the feed carries.
pub const FEED_ENTRIES: usize = 50;

fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// `/feed.xml` for `served` (what the site serves now, newest change first).
pub fn atom(site: &Site, public_url: &str, served: &[Entry]) -> String {
    let base = site_base(site, public_url);
    let ctx = Ctx::new(site);
    let mut entries: Vec<&Entry> = served.iter().collect();
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.publish_at.unwrap_or(entry.updated_at)));
    entries.truncate(FEED_ENTRIES);
    let updated = served
        .iter()
        .map(|entry| entry.updated_at)
        .max()
        .map(time_text)
        .unwrap_or_else(|| time_text(0));
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n\
  <id>{base}/</id>\n  <title>{}</title>\n  <updated>{updated}</updated>\n\
  <author><name>{}</name></author>\n\
  <link rel=\"self\" type=\"application/atom+xml\" href=\"{base}/feed.xml\"/>\n\
  <link rel=\"alternate\" type=\"text/html\" href=\"{base}/\"/>\n",
        xml(&ctx.plain(&site.sections.feed)),
        xml(&site.info.operator.name),
        base = xml(&base),
    );
    for entry in entries {
        let item = &entry.item;
        let url = format!("{base}/{}/{}", item.kind.section().as_str(), item.slug);
        let body = super::markdown::render(&ctx, &item.body).html;
        out.push_str(&format!(
            "  <entry>\n    <id>{url}</id>\n    <title>{}</title>\n    <updated>{}</updated>\n",
            xml(&words(&ctx, &item.title)),
            time_text(entry.updated_at),
            url = xml(&url),
        ));
        if let Some(at) = entry.publish_at {
            out.push_str(&format!("    <published>{}</published>\n", time_text(at)));
        }
        out.push_str(&format!(
            "    <author><name>{}</name></author>\n    <link rel=\"alternate\" type=\"text/html\" href=\"{}\"/>\n\
    <summary>{}</summary>\n",
            xml(&words(&ctx, &item.author)),
            xml(&url),
            xml(&words(&ctx, &item.description)),
        ));
        for tag in &item.tags {
            out.push_str(&format!("    <category term=\"{}\"/>\n", xml(tag)));
        }
        if !body.is_empty() {
            out.push_str(&format!(
                "    <content type=\"html\">{}</content>\n",
                xml(&body)
            ));
        }
        out.push_str("  </entry>\n");
    }
    out.push_str("</feed>\n");
    out
}

/// The sitemap's lines for `served`: each section that has items (as of its newest change), then
/// each item, as `(address, day it last changed)`.
pub fn sitemap(site: &Site, public_url: &str, served: &[Entry]) -> Vec<(String, String)> {
    let base = site_base(site, public_url);
    let day = |secs: i64| time_text(secs)[..10].to_string();
    let mut out = Vec::new();
    for section in Section::ALL {
        let newest = served
            .iter()
            .filter(|entry| entry.section() == section)
            .map(|entry| entry.updated_at)
            .max();
        if let Some(newest) = newest {
            out.push((format!("{base}/{}", section.as_str()), day(newest)));
        }
    }
    let mut items: Vec<&Entry> = served.iter().collect();
    items.sort_by(|a, b| (a.section(), &a.item.slug).cmp(&(b.section(), &b.item.slug)));
    for entry in items {
        out.push((
            format!("{base}/{}/{}", entry.section().as_str(), entry.item.slug),
            day(entry.updated_at),
        ));
    }
    out
}
