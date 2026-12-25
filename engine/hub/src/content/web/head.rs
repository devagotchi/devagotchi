//! What a content page tells search engines and link previews: its description, its canonical
//! address on the site's own domain, its Open Graph card (an `article` with its times, author and
//! tags, and its own share picture over the site's), the feed's link, and its structured data:
//! `BlogPosting` for a post or a changelog entry, `TechArticle` for a guide or a help article,
//! `HowTo` with each `HowToStep` (and the part of its video each step is, as a `Clip`), and
//! `VideoObject` for a video (schema.org; Google's video structured data asks for its name,
//! thumbnail and upload date). JSON-LD is data, never run.

use serde_json::{Value, json};

use super::super::schema::model::{Item, Kind};
use super::super::schema::service::time_text;
use super::super::service::Entry;
use crate::site::discovery::{site_base, words};
use crate::site::text::attr;
use crate::site::{Asset, Ctx, Site};

/// One page's card.
pub struct Card<'a> {
    pub path: &'a str,
    /// Its whole title, as its `<title>` says it (`site::discovery::whole_title`, or the title staff
    /// gave a section's index in Cloud Admin › Site).
    pub title: &'a str,
    pub description: &'a str,
    /// Keep it out of search results: a section's index staff set so.
    pub noindex: bool,
    /// The site's picture staff chose for a section's index, by name, over the site's preview.
    pub image: Option<&'a str>,
    /// The item it is, for an article's times, author, tags and picture.
    pub entry: Option<&'a Entry>,
    pub json_ld: Vec<Value>,
}

fn hub(public_url: &str) -> &str {
    public_url.trim_end_matches('/')
}

/// The picture an item's card shows: its own, else the site's preview.
pub fn picture<'a>(site: &'a Site, item: Option<&Item>) -> Option<&'a Asset> {
    item.and_then(|item| site.named(item.share_image.as_ref()))
        .or_else(|| site.named(site.info.assets.preview.as_ref()))
}

/// The page's `<head>` additions.
pub fn head(site: &Site, public_url: &str, card: &Card) -> String {
    let url = format!("{}{}", site_base(site, public_url), card.path);
    let title = card.title;
    let description = if card.description.is_empty() {
        site.info.product.description.as_str()
    } else {
        card.description
    };
    let mut out = String::new();
    let mut tag = |kind: &str, key: &str, value: &str| {
        if !value.is_empty() {
            out.push_str(&format!(
                "<meta {kind}=\"{key}\" content=\"{}\">",
                attr(value)
            ));
        }
    };
    tag("name", "description", description);
    if card.noindex {
        tag("name", "robots", "noindex");
    }
    tag(
        "property",
        "og:type",
        if card.entry.is_some() {
            "article"
        } else {
            "website"
        },
    );
    tag("property", "og:site_name", site.name());
    tag("property", "og:title", title);
    tag("property", "og:description", description);
    tag("property", "og:url", &url);
    if let Some(entry) = card.entry {
        if let Some(at) = entry.publish_at {
            tag("property", "article:published_time", &time_text(at));
        }
        tag(
            "property",
            "article:modified_time",
            &time_text(entry.updated_at),
        );
        tag("property", "article:author", &entry.item.author);
        for keyword in &entry.item.tags {
            tag("property", "article:tag", keyword);
        }
    }
    let shown = card
        .image
        .and_then(|name| site.assets.get(name))
        .or_else(|| picture(site, card.entry.map(|entry| &entry.item)));
    if let Some(image) = shown {
        tag(
            "property",
            "og:image",
            &format!("{}{}", hub(public_url), image.url()),
        );
        tag("property", "og:image:type", image.mime);
        if let Some((width, height)) = image.png_size() {
            tag("property", "og:image:width", &width.to_string());
            tag("property", "og:image:height", &height.to_string());
        }
    }
    tag(
        "name",
        "twitter:card",
        if shown.is_some() {
            "summary_large_image"
        } else {
            "summary"
        },
    );
    tag("name", "twitter:title", title);
    tag("name", "twitter:description", description);
    out.push_str(&format!("<link rel=\"canonical\" href=\"{}\">", attr(&url)));
    out.push_str(&format!(
        "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"{}\" href=\"{}/feed.xml\">",
        attr(&Ctx::new(site).plain(&site.sections.feed)),
        attr(&site_base(site, public_url))
    ));
    for data in &card.json_ld {
        let text = data
            .to_string()
            .replace('<', "\\u003c")
            .replace('>', "\\u003e")
            .replace('&', "\\u0026");
        out.push_str(&format!(
            "<script type=\"application/ld+json\">{text}</script>"
        ));
    }
    out
}

/// `m:ss`, a part of a video as a person reads it.
pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The item's structured data.
pub fn json_ld(site: &Site, public_url: &str, entry: &Entry) -> Vec<Value> {
    let item = &entry.item;
    let ctx = Ctx::new(site);
    let base = site_base(site, public_url);
    let url = format!("{base}/{}/{}", item.kind.section().as_str(), item.slug);
    let image =
        picture(site, Some(item)).map(|asset| format!("{}{}", hub(public_url), asset.url()));
    let published = entry.publish_at.map(time_text);
    let modified = time_text(entry.updated_at);
    let author = json!({ "@type": "Person", "name": words(&ctx, &item.author) });
    let publisher = json!({ "@type": "Organization", "name": site.info.operator.name });
    let title = words(&ctx, &item.title);
    let description = words(&ctx, &item.description);
    let video = item
        .video
        .as_ref()
        .map(|_| video_object(site, public_url, entry, &url));
    let mut data = match item.kind {
        Kind::Post | Kind::Changelog | Kind::Guide | Kind::Support => json!({
            "@context": "https://schema.org",
            "@type": if matches!(item.kind, Kind::Post | Kind::Changelog) { "BlogPosting" } else { "TechArticle" },
            "headline": title,
            "description": description,
            "url": url,
            "mainEntityOfPage": url,
            "author": author,
            "publisher": publisher,
            "dateModified": modified,
        }),
        Kind::HowTo => {
            let steps: Vec<Value> = item
                .steps
                .iter()
                .enumerate()
                .map(|(n, step)| {
                    let mut value = json!({
                        "@type": "HowToStep",
                        "position": n + 1,
                        "name": words(&ctx, &step.title),
                        "text": words(&ctx, &step.text),
                        "url": format!("{url}#step-{}", n + 1),
                    });
                    if let Some(picture) =
                        step.image.as_ref().and_then(|name| site.assets.get(name))
                    {
                        value["image"] = format!("{}{}", hub(public_url), picture.url()).into();
                    }
                    if let (Some(start), Some(end)) = (step.start, step.end) {
                        value["video"] = json!({
                            "@type": "Clip",
                            "name": words(&ctx, &step.title),
                            "startOffset": start,
                            "endOffset": end,
                            "url": format!("{url}#step-{}", n + 1),
                        });
                    }
                    value
                })
                .collect();
            let mut how = json!({
                "@context": "https://schema.org",
                "@type": "HowTo",
                "name": title,
                "description": description,
                "url": url,
                "step": steps,
            });
            if let Some(minutes) = item.minutes {
                how["totalTime"] = format!("PT{minutes}M").into();
            }
            if let Some(video) = &video {
                how["video"] = video.clone();
            }
            return vec![how];
        }
        Kind::Video => {
            return video.into_iter().collect();
        }
    };
    if let Some(published) = published {
        data["datePublished"] = published.into();
    }
    if let Some(image) = image {
        data["image"] = image.into();
    }
    if !item.tags.is_empty() {
        data["keywords"] = item.tags.join(", ").into();
    }
    if let Some(video) = video {
        data["video"] = video;
    }
    vec![data]
}

/// The item's video as a `VideoObject`: its player on YouTube's privacy-enhanced domain, or its
/// file on this hub.
fn video_object(site: &Site, public_url: &str, entry: &Entry, url: &str) -> Value {
    let item = &entry.item;
    let ctx = Ctx::new(site);
    let source = item.video.as_ref().expect("a video");
    let mut video = json!({
        "@context": "https://schema.org",
        "@type": "VideoObject",
        "name": words(&ctx, &item.title),
        "description": words(&ctx, &item.description),
        "uploadDate": time_text(entry.publish_at.unwrap_or(entry.updated_at)),
        "url": url,
    });
    if let Some(thumbnail) = picture(site, Some(item)) {
        video["thumbnailUrl"] = format!("{}{}", hub(public_url), thumbnail.url()).into();
    }
    if let Some(id) = &source.youtube {
        video["embedUrl"] = format!("https://www.youtube-nocookie.com/embed/{id}").into();
    }
    if let Some(file) = source.file.as_ref().and_then(|name| site.assets.get(name)) {
        video["contentUrl"] = format!("{}{}", hub(public_url), file.url()).into();
    }
    if let Some(seconds) = source.seconds {
        video["duration"] = format!("PT{seconds}S").into();
    }
    video
}
