//! A site's content files: one item a file, and the words of the content pages.
//!
//! ```text
//! content/guides/connect-claude.md
//! +++
//! kind = "how_to"                     # in guides/: a guide unless it says how_to
//! title = "Connect Claude to {product}"
//! description = "Four steps, about two minutes."
//! author = "The {operator} team"
//! tags = ["claude", "setup"]
//! status = "published"                # draft, scheduled or published
//! published = 2026-12-21              # or "2026-12-21T09:00:00Z"; a scheduled item's time
//! share_image = "preview.png"         # one of the site's pictures
//! [[steps]]
//! title = "Open Claude's connectors"
//! text = "In Claude: Customize, Connectors, Add."
//! +++
//! The body, in Markdown.
//! ```

use serde::Deserialize;

use crate::site::content::schema::model::{Item, Kind, Section, Status, Step, VideoSource};
use crate::site::content::schema::service::{is_slug, parse_time};

/// One item a site's file gives, with its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seeded {
    /// Its path in the site directory (`content/blog/welcome.md`).
    pub file: String,
    pub item: Item,
    pub status: Status,
    /// When it went out, or goes out when scheduled.
    pub publish_at: Option<i64>,
    /// When it last changed: its `updated`, else its `published`.
    pub updated_at: i64,
}

/// A file's front matter: an item's fields, its state and its dates.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Head {
    #[serde(default)]
    kind: Option<Kind>,
    title: String,
    description: String,
    author: String,
    #[serde(default)]
    tags: Vec<String>,
    status: Status,
    #[serde(default)]
    published: Option<toml::Value>,
    #[serde(default)]
    updated: Option<toml::Value>,
    #[serde(default)]
    share_image: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    order: Option<u32>,
    #[serde(default)]
    release: Option<String>,
    #[serde(default)]
    steps: Vec<Step>,
    #[serde(default)]
    minutes: Option<u32>,
    #[serde(default)]
    video: Option<VideoSource>,
}

/// A date as TOML writes it (`2026-12-21`, unquoted) or as a string, in Unix seconds.
fn date(name: &str, value: &toml::Value) -> Result<i64, String> {
    let text = match value {
        toml::Value::String(text) => text.clone(),
        toml::Value::Datetime(at) => at.to_string(),
        _ => {
            return Err(format!(
                "{name} is a date: 2026-12-21 or 2026-12-21T09:00:00Z"
            ));
        }
    };
    parse_time(&text).ok_or_else(|| {
        format!("{name} = {text:?} is not a date: 2026-12-21 or 2026-12-21T09:00:00Z")
    })
}

/// Read the file at `path` (`content/<section>/<slug>.md`). The error says what to fix; the item's
/// own check (`schema::service::problems`) runs when the site is checked, with its pictures.
pub fn parse(path: &str, text: &str) -> Result<Seeded, String> {
    let fail = |why: String| format!("{path}: {why}");
    let (section, slug) = path
        .strip_prefix("content/")
        .and_then(|rest| rest.split_once('/'))
        .and_then(|(section, file)| Some((Section::parse(section)?, file.strip_suffix(".md")?)))
        .ok_or_else(|| {
            fail("a content file is content/<blog|guides|videos|changelog|help>/<slug>.md".into())
        })?;
    if !is_slug(slug) {
        return Err(fail(format!(
            "{slug:?} is not a slug: name the file in lowercase words joined by dashes"
        )));
    }
    let text = text.replace("\r\n", "\n");
    let rest = text
        .strip_prefix("+++\n")
        .ok_or_else(|| fail("opens with its front matter between +++ lines (TOML)".into()))?;
    let (head, body) = match rest.split_once("\n+++\n") {
        Some(parts) => parts,
        None => rest
            .strip_suffix("\n+++")
            .map(|head| (head, ""))
            .ok_or_else(|| fail("its front matter has no closing +++".into()))?,
    };
    let head: Head =
        toml::from_str(head).map_err(|error| fail(format!("front matter: {error}")))?;
    let kind = head.kind.unwrap_or(section.default_kind());
    if kind.section() != section {
        return Err(fail(format!(
            "a {} lives in content/{}/, not content/{}/",
            kind.as_str(),
            kind.section().as_str(),
            section.as_str()
        )));
    }
    let published = head
        .published
        .as_ref()
        .map(|value| date("published", value))
        .transpose()
        .map_err(fail)?;
    let updated = head
        .updated
        .as_ref()
        .map(|value| date("updated", value))
        .transpose()
        .map_err(fail)?;
    if head.status != Status::Draft && published.is_none() {
        return Err(fail(format!(
            "a {} item needs published = <date>: when it went out, or goes out",
            head.status.as_str()
        )));
    }
    let item = Item {
        kind,
        slug: slug.to_string(),
        title: head.title,
        description: head.description,
        author: head.author,
        tags: head.tags,
        body: body.trim_start_matches('\n').to_string(),
        share_image: head.share_image,
        category: head.category,
        order: head.order,
        release: head.release,
        steps: head.steps,
        minutes: head.minutes,
        video: head.video,
    };
    Ok(Seeded {
        file: path.to_string(),
        item,
        status: head.status,
        publish_at: published,
        updated_at: updated.or(published).unwrap_or(0),
    })
}

/// `content/sections.json`: every word the content pages say around the items. A site's file may
/// give only the words it changes.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    /// The name of the row of section links over each page.
    pub nav: String,
    pub sections: SectionsWords,
    pub kinds: KindWords,
    /// `{author}`.
    pub by: String,
    /// `{date}`.
    pub published: String,
    /// `{date}`.
    pub updated: String,
    pub tags: String,
    /// A tag page's title: `{tag}`.
    pub tag_title: String,
    /// A tag page's description: `{tag}`.
    pub tag_description: String,
    pub steps: String,
    /// `{n}`.
    pub step: String,
    /// `{minutes}`.
    pub minutes: String,
    /// The button that loads and plays a YouTube video.
    pub play: String,
    /// Under it: that it comes from YouTube once pressed.
    pub play_note: String,
    /// A step's button that plays its part of the video.
    pub watch_step: String,
    /// `{start}`, `{end}`.
    pub in_video: String,
    /// `{release}`.
    pub release: String,
    /// The list of a page's headings.
    pub contents: String,
    /// The feed's title.
    pub feed: String,
    /// The group of a guide or help article with no category.
    pub other: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionsWords {
    pub blog: SectionWords,
    pub guides: SectionWords,
    pub videos: SectionWords,
    pub changelog: SectionWords,
    pub help: SectionWords,
}

/// A section's index page: its title, what it holds, and what it says while it holds nothing.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionWords {
    pub title: String,
    pub description: String,
    pub empty: String,
}

/// What each kind is called on its page.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindWords {
    pub post: String,
    pub guide: String,
    pub how_to: String,
    pub video: String,
    pub changelog: String,
    pub support: String,
}

impl Words {
    pub fn section(&self, section: Section) -> &SectionWords {
        let all = &self.sections;
        match section {
            Section::Blog => &all.blog,
            Section::Guides => &all.guides,
            Section::Videos => &all.videos,
            Section::Changelog => &all.changelog,
            Section::Help => &all.help,
        }
    }

    pub fn kind(&self, kind: Kind) -> &str {
        let all = &self.kinds;
        match kind {
            Kind::Post => &all.post,
            Kind::Guide => &all.guide,
            Kind::HowTo => &all.how_to,
            Kind::Video => &all.video,
            Kind::Changelog => &all.changelog,
            Kind::Support => &all.support,
        }
    }
}
