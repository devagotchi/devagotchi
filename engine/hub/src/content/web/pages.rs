//! The content pages' bodies: a section's index (`/blog`: newest first; `/guides`, `/help`: by
//! category, then order, as a docs sidebar groups them), one item's page, and a tag's page. Every
//! word around the items is the site's (`content/sections.json`); every item's words go through the
//! site's inline markup, so nothing in them becomes HTML of its own.

use super::super::schema::model::{Item, Kind, Section, VideoSource};
use super::super::schema::service::time_text;
use super::super::service::Entry;
use super::head::{clock, picture};
use super::markdown;
use crate::site::text::attr;
use crate::site::{Ctx, Site};

/// The day an item went out or changed, as `2026-12-21` (ISO 8601), for a `<time>`.
fn day(secs: i64) -> (String, String) {
    let full = time_text(secs);
    (full[..10].to_string(), full)
}

/// `words` with `{date}` filled by the day of `secs`, as a `<time>`.
fn dated(site: &Site, words: &str, secs: i64) -> String {
    let (shown, full) = day(secs);
    format!(
        "<time datetime=\"{full}\">{}</time>",
        Ctx::new(site).with("date", shown).inline(words)
    )
}

/// The row of section links over every content page: those that have items, and this one.
pub fn sections_nav(site: &Site, served: &[Entry], current: Option<Section>) -> String {
    let ctx = Ctx::new(site);
    let words = &site.sections;
    let mut out = format!(
        "<nav class=\"sections\" aria-label=\"{}\"><ul>",
        attr(&ctx.plain(&words.nav))
    );
    for section in Section::ALL {
        let has = served.iter().any(|entry| entry.section() == section);
        if !has && current != Some(section) {
            continue;
        }
        let here = if current == Some(section) {
            " aria-current=\"page\""
        } else {
            ""
        };
        out.push_str(&format!(
            "<li><a href=\"/{}\"{here}>{}</a></li>",
            section.as_str(),
            ctx.inline(&words.section(section).title)
        ));
    }
    out.push_str("</ul></nav>");
    out
}

/// The line under an item's title: its author, when it went out and changed, and its release.
fn byline(site: &Site, entry: &Entry) -> String {
    let words = &site.sections;
    let item = &entry.item;
    let mut parts = vec![
        Ctx::new(site)
            .with("author", Ctx::new(site).plain(&item.author))
            .inline(&words.by),
    ];
    if let Some(at) = entry.publish_at {
        parts.push(dated(site, &words.published, at));
    }
    if entry
        .publish_at
        .is_none_or(|at| day(at).0 != day(entry.updated_at).0)
    {
        parts.push(dated(site, &words.updated, entry.updated_at));
    }
    if let Some(release) = &item.release {
        parts.push(
            Ctx::new(site)
                .with("release", release.clone())
                .inline(&words.release),
        );
    }
    format!("<p class=\"meta\">{}</p>", parts.join(" · "))
}

fn tags(site: &Site, item: &Item) -> String {
    if item.tags.is_empty() {
        return String::new();
    }
    let ctx = Ctx::new(site);
    let mut out = format!(
        "<ul class=\"tags\" aria-label=\"{}\">",
        attr(&ctx.plain(&site.sections.tags))
    );
    for tag in &item.tags {
        out.push_str(&format!("<li><a href=\"/tags/{tag}\">{tag}</a></li>"));
    }
    out.push_str("</ul>");
    out
}

/// One item in a list: its title as the link, its line, what it is about and its tags.
fn card(site: &Site, entry: &Entry, kind: bool, level: u8) -> String {
    let ctx = Ctx::new(site);
    let item = &entry.item;
    let label = if kind {
        format!(
            "<p class=\"kicker\">{}</p>",
            ctx.inline(site.sections.kind(item.kind))
        )
    } else {
        String::new()
    };
    format!(
        "<li class=\"card item\"><article>{label}<h{level}><a href=\"/{}/{}\">{}</a></h{level}>{}<p>{}</p>{}</article></li>",
        item.kind.section().as_str(),
        item.slug,
        ctx.inline(&item.title),
        byline(site, entry),
        ctx.inline(&item.description),
        tags(site, item)
    )
}

/// `/<section>`: its items, newest first or by category.
pub fn index(site: &Site, section: Section, served: &[Entry]) -> String {
    let ctx = Ctx::new(site);
    let words = site.sections.section(section);
    let mut out = sections_nav(site, served, Some(section));
    out.push_str(&format!(
        "<header class=\"content-head\"><h1>{}</h1><p class=\"lede\">{}</p></header>",
        ctx.inline(&words.title),
        ctx.inline(&words.description)
    ));
    let mut items: Vec<&Entry> = served.iter().filter(|e| e.section() == section).collect();
    if items.is_empty() {
        out.push_str(&format!(
            "<p class=\"empty\">{}</p>",
            ctx.inline(&words.empty)
        ));
        return out;
    }
    if section.by_date() {
        items.sort_by_key(|entry| std::cmp::Reverse(entry.publish_at.unwrap_or(entry.updated_at)));
        out.push_str("<ol class=\"entries\">");
        for entry in items {
            out.push_str(&card(site, entry, false, 2));
        }
        out.push_str("</ol>");
        return out;
    }
    items.sort_by(|a, b| {
        (
            a.item.category.is_none(),
            &a.item.category,
            a.item.order.unwrap_or(u32::MAX),
            &a.item.title,
        )
            .cmp(&(
                b.item.category.is_none(),
                &b.item.category,
                b.item.order.unwrap_or(u32::MAX),
                &b.item.title,
            ))
    });
    let mut group: Option<Option<&String>> = None;
    for entry in items {
        let category = entry.item.category.as_ref();
        if group != Some(category) {
            if group.is_some() {
                out.push_str("</ul></section>");
            }
            let name = category.map_or_else(|| ctx.inline(&site.sections.other), |c| ctx.inline(c));
            out.push_str(&format!(
                "<section class=\"group\"><h2>{name}</h2><ul class=\"entries\">"
            ));
            group = Some(category);
        }
        out.push_str(&card(
            site,
            entry,
            entry.item.kind != section.default_kind(),
            3,
        ));
    }
    out.push_str("</ul></section>");
    out
}

/// `/tags/<tag>`: every item with it, newest first.
pub fn tag(site: &Site, tag: &str, served: &[Entry]) -> String {
    let words = &site.sections;
    let mut out = sections_nav(site, served, None);
    out.push_str(&format!(
        "<header class=\"content-head\"><h1>{}</h1></header><ol class=\"entries\">",
        Ctx::new(site).with("tag", tag).inline(&words.tag_title)
    ));
    let mut items: Vec<&Entry> = served
        .iter()
        .filter(|entry| entry.item.tags.iter().any(|t| t == tag))
        .collect();
    items.sort_by_key(|entry| std::cmp::Reverse(entry.publish_at.unwrap_or(entry.updated_at)));
    for entry in items {
        out.push_str(&card(site, entry, true, 2));
    }
    out.push_str("</ol>");
    out
}

/// What the page loads besides itself: a YouTube player (on a press) or a video file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Plays {
    pub youtube: bool,
    pub file: bool,
}

/// The item's player: a YouTube video as a button that loads it from YouTube's privacy-enhanced
/// domain when pressed (a link to the video without script), or the site's own file.
fn player(ctx: &Ctx, item: &Item, video: &VideoSource, plays: &mut Plays) -> String {
    let site = ctx.site;
    let poster = picture(site, Some(item));
    if let Some(id) = &video.youtube {
        plays.youtube = true;
        let image = poster
            .map(|asset| {
                format!(
                    "<img src=\"{}\" alt=\"\" loading=\"lazy\">",
                    attr(&asset.url())
                )
            })
            .unwrap_or_default();
        return format!(
            "<figure class=\"player\"><div class=\"frame\" data-youtube=\"{id}\" data-title=\"{}\">{image}\
<a class=\"play\" href=\"https://www.youtube.com/watch?v={id}\"><span class=\"play-mark\" aria-hidden=\"true\"></span>\
<span>{}</span></a></div><figcaption>{}</figcaption></figure>",
            attr(&ctx.plain(&item.title)),
            ctx.inline(&site.sections.play),
            ctx.inline(&site.sections.play_note)
        );
    }
    let Some(file) = video.file.as_ref().and_then(|name| site.assets.get(name)) else {
        return String::new();
    };
    plays.file = true;
    let poster = poster
        .map(|asset| format!(" poster=\"{}\"", attr(&asset.url())))
        .unwrap_or_default();
    format!(
        "<figure class=\"player\"><video class=\"frame\" controls preload=\"none\" src=\"{}\"{poster} title=\"{}\"></video></figure>",
        attr(&file.url()),
        attr(&ctx.plain(&item.title))
    )
}

/// One item's page body, and what it plays.
pub fn item(site: &Site, entry: &Entry, served: &[Entry]) -> (String, Plays) {
    let ctx = Ctx::new(site);
    let item = &entry.item;
    let words = &site.sections;
    let section = item.kind.section();
    let mut plays = Plays::default();
    let mut out = sections_nav(site, served, Some(section));
    out.push_str(&format!(
        "<article class=\"entry\"><header class=\"content-head\"><p class=\"kicker\"><a href=\"/{}\">{}</a> · {}</p>\
<h1>{}</h1><p class=\"lede\">{}</p>{}</header>",
        section.as_str(),
        ctx.inline(&words.section(section).title),
        ctx.inline(words.kind(item.kind)),
        ctx.inline(&item.title),
        ctx.inline(&item.description),
        byline(site, entry)
    ));
    if let Some(video) = &item.video {
        out.push_str(&player(&ctx, item, video, &mut plays));
    }
    let drawn = markdown::render(&ctx, &item.body);
    if matches!(item.kind, Kind::Guide | Kind::Support) && drawn.headings.len() >= 3 {
        out.push_str(&format!(
            "<nav class=\"toc\" aria-labelledby=\"toc\"><h2 id=\"toc\">{}</h2><ol>",
            ctx.inline(&words.contents)
        ));
        for (id, text) in &drawn.headings {
            out.push_str(&format!(
                "<li><a href=\"#{}\">{}</a></li>",
                attr(id),
                crate::site::text::escape_text(text)
            ));
        }
        out.push_str("</ol></nav>");
    }
    if !drawn.html.is_empty() {
        out.push_str(&format!("<div class=\"prose\">{}</div>", drawn.html));
    }
    if !item.steps.is_empty() {
        out.push_str(&steps(&ctx, item));
    }
    out.push_str(&tags(site, item));
    out.push_str("</article>");
    (out, plays)
}

/// A how-to's steps, in order, each with its picture and the part of the video it is.
fn steps(ctx: &Ctx, item: &Item) -> String {
    let words = &ctx.site.sections;
    let mut out = String::new();
    if let Some(minutes) = item.minutes {
        out.push_str(&format!(
            "<p class=\"meta\">{}</p>",
            Ctx::new(ctx.site)
                .with("minutes", minutes.to_string())
                .inline(&words.minutes)
        ));
    }
    out.push_str(&format!(
        "<h2 id=\"steps\">{}</h2><ol class=\"how-steps\">",
        ctx.inline(&words.steps)
    ));
    for (n, step) in item.steps.iter().enumerate() {
        let number = Ctx::new(ctx.site)
            .with("n", (n + 1).to_string())
            .inline(&words.step);
        out.push_str(&format!(
            "<li id=\"step-{}\"><h3><span class=\"step-n\">{number}</span> {}</h3><p>{}</p>",
            n + 1,
            ctx.inline(&step.title),
            ctx.inline(&step.text)
        ));
        if let Some(image) = &step.image {
            markdown::figure(ctx, &step.title, image, &mut out);
        }
        if let (Some(start), Some(end)) = (step.start, step.end) {
            let part = Ctx::new(ctx.site)
                .with("start", clock(start))
                .with("end", clock(end))
                .inline(&words.in_video);
            out.push_str(&format!(
                "<p class=\"segment\">{part} <button type=\"button\" class=\"seek\" data-start=\"{start}\" data-end=\"{end}\" hidden>{}</button></p>",
                ctx.inline(&words.watch_step)
            ));
        }
        out.push_str("</li>");
    }
    out.push_str("</ol>");
    out
}
