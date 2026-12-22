//! The content model's types and its one check. An item is a [`Kind`] of content with the fields
//! every kind has (slug, title, description, author, tags, share image) and those its kind adds
//! ([`TYPES`]): a how-to's ordered steps, a video's source, a changelog entry's release, a help
//! article's category. Its state (draft, scheduled, published) and its times are kept beside it,
//! not in it ([`Status`]). Nothing here reads a file or the store.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const MAX_SLUG: usize = 80;
pub const MAX_TITLE: usize = 120;
pub const MAX_DESCRIPTION: usize = 300;
pub const MAX_AUTHOR: usize = 80;
pub const MAX_TAGS: usize = 8;
pub const MAX_TAG: usize = 32;
pub const MAX_BODY: usize = 100_000;
pub const MAX_STEPS: usize = 30;
pub const MAX_STEP_TEXT: usize = 2_000;
pub const MAX_CATEGORY: usize = 40;
pub const MAX_RELEASE: usize = 40;
pub const MAX_MINUTES: u32 = 600;
pub const MAX_ORDER: u32 = 1_000;
/// A video's length, in seconds: twelve hours.
pub const MAX_SECONDS: u32 = 43_200;

/// What an item is. Each kind has its own fields ([`TYPES`]) and lives in one [`Section`].
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A blog post.
    Post,
    /// A guide: a longer explanation, listed in its category.
    Guide,
    /// A how-to: ordered steps, each with its text, a picture and a part of the video.
    HowTo,
    /// A video: on YouTube, or a file of the site's (a Remotion render).
    Video,
    /// What one release changed.
    Changelog,
    /// A help article, in its category.
    Support,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Post,
        Kind::Guide,
        Kind::HowTo,
        Kind::Video,
        Kind::Changelog,
        Kind::Support,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Post => "post",
            Kind::Guide => "guide",
            Kind::HowTo => "how_to",
            Kind::Video => "video",
            Kind::Changelog => "changelog",
            Kind::Support => "support",
        }
    }

    pub fn parse(text: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.as_str() == text)
    }

    /// Where items of this kind are served.
    pub fn section(self) -> Section {
        match self {
            Kind::Post => Section::Blog,
            Kind::Guide | Kind::HowTo => Section::Guides,
            Kind::Video => Section::Videos,
            Kind::Changelog => Section::Changelog,
            Kind::Support => Section::Help,
        }
    }

    /// Its fields beyond the ones every kind has.
    pub fn rule(self) -> &'static TypeRule {
        TYPES
            .iter()
            .find(|rule| rule.kind == self)
            .expect("every kind has its rule")
    }
}

/// Where items are served: `/<section>` lists them, `/<section>/<slug>` is one. A slug is unique
/// in its section, so a guide and a how-to never share an address.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Blog,
    Guides,
    Videos,
    Changelog,
    Help,
}

impl Section {
    pub const ALL: [Section; 5] = [
        Section::Blog,
        Section::Guides,
        Section::Videos,
        Section::Changelog,
        Section::Help,
    ];

    /// Its path segment, and the folder of the site's `content/` its files are in.
    pub fn as_str(self) -> &'static str {
        match self {
            Section::Blog => "blog",
            Section::Guides => "guides",
            Section::Videos => "videos",
            Section::Changelog => "changelog",
            Section::Help => "help",
        }
    }

    pub fn parse(text: &str) -> Option<Section> {
        Section::ALL
            .into_iter()
            .find(|section| section.as_str() == text)
    }

    /// The kind a site's file in this folder is unless it says otherwise.
    pub fn default_kind(self) -> Kind {
        match self {
            Section::Blog => Kind::Post,
            Section::Guides => Kind::Guide,
            Section::Videos => Kind::Video,
            Section::Changelog => Kind::Changelog,
            Section::Help => Kind::Support,
        }
    }

    /// Whether its index lists the newest first (the blog, videos, the changelog) rather than by
    /// category and order (guides, help), as a docs sidebar does.
    pub fn by_date(self) -> bool {
        matches!(self, Section::Blog | Section::Videos | Section::Changelog)
    }
}

/// Where an item is in its life. A draft is never served; a scheduled item is served from its
/// time; a published one is served.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Draft,
    Scheduled,
    Published,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Draft => "draft",
            Status::Scheduled => "scheduled",
            Status::Published => "published",
        }
    }

    pub fn parse(text: &str) -> Option<Status> {
        [Status::Draft, Status::Scheduled, Status::Published]
            .into_iter()
            .find(|status| status.as_str() == text)
    }

    /// Whether an item in this state, going out at `publish_at`, is served at `now`.
    pub fn served(self, publish_at: Option<i64>, now: i64) -> bool {
        match self {
            Status::Draft => false,
            Status::Published => true,
            Status::Scheduled => publish_at.is_some_and(|at| at <= now),
        }
    }
}

/// One item's fields, as a site's file, the Cloud Admin form and the store all give them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub kind: Kind,
    /// Its address in its section: lowercase words joined by `-`.
    pub slug: String,
    pub title: String,
    /// What a search result and a link preview say about it.
    pub description: String,
    pub author: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Markdown (`content::web`): headings, lists, tables, code, pictures of the site's.
    #[serde(default)]
    pub body: String,
    /// The picture link previews show: one of the site's pictures (`assets/`).
    #[serde(default)]
    pub share_image: Option<String>,
    /// A guide's or a help article's group in its section's list.
    #[serde(default)]
    pub category: Option<String>,
    /// A guide's place in its category, lowest first.
    #[serde(default)]
    pub order: Option<u32>,
    /// The release a changelog entry is for (`0.2.0`).
    #[serde(default)]
    pub release: Option<String>,
    /// A how-to's steps, in order.
    #[serde(default)]
    pub steps: Vec<Step>,
    /// About how long a how-to takes, in minutes.
    #[serde(default)]
    pub minutes: Option<u32>,
    /// A video's source; a how-to's video, when it has one.
    #[serde(default)]
    pub video: Option<VideoSource>,
}

/// One step of a how-to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub title: String,
    /// What to do, with the same inline markup as a paragraph.
    pub text: String,
    /// One of the site's pictures.
    #[serde(default)]
    pub image: Option<String>,
    /// Where this step starts in the how-to's video, in seconds.
    #[serde(default)]
    pub start: Option<u32>,
    /// Where it ends.
    #[serde(default)]
    pub end: Option<u32>,
}

/// Where a video plays from: a YouTube video (embedded privacy-enhanced, loaded on a press), or
/// a file of the site's (`assets/`, MP4 or WebM).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct VideoSource {
    /// The video's id on YouTube: the 11 characters after `watch?v=`.
    #[serde(default)]
    pub youtube: Option<String>,
    /// A video file of the site's.
    #[serde(default)]
    pub file: Option<String>,
    /// Its length in seconds.
    #[serde(default)]
    pub seconds: Option<u32>,
    /// Made from a how-to's steps with the site's video composition (`apps/turnkey-video`).
    #[serde(default)]
    pub rendered: bool,
}

/// How a field is filled in on the Cloud Admin form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum Input {
    Text,
    LongText,
    Markdown,
    Tags,
    Picture,
    Number,
    Steps,
    Video,
}

/// One field of a kind: its name in [`Item`], how it is filled in, whether it must be, and its
/// bound (characters, items or the largest number).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldRule {
    pub name: &'static str,
    pub input: Input,
    pub required: bool,
    pub max: u32,
}

const fn field(name: &'static str, input: Input, required: bool, max: usize) -> FieldRule {
    FieldRule {
        name,
        input,
        required,
        max: max as u32,
    }
}

/// The fields every kind has.
pub const COMMON: [FieldRule; 6] = [
    field("slug", Input::Text, true, MAX_SLUG),
    field("title", Input::Text, true, MAX_TITLE),
    field("description", Input::LongText, true, MAX_DESCRIPTION),
    field("author", Input::Text, true, MAX_AUTHOR),
    field("tags", Input::Tags, false, MAX_TAGS),
    field("share_image", Input::Picture, false, 0),
];

const BODY: FieldRule = field("body", Input::Markdown, true, MAX_BODY);
const BODY_OPTIONAL: FieldRule = field("body", Input::Markdown, false, MAX_BODY);
const VIDEO_OPTIONAL: FieldRule = field("video", Input::Video, false, 0);

/// One kind's own fields, beyond [`COMMON`]: its field group.
#[derive(Debug)]
pub struct TypeRule {
    pub kind: Kind,
    pub fields: &'static [FieldRule],
}

/// Every kind's field group: the one list the check, the seeds and the form all read.
pub const TYPES: [TypeRule; 6] = [
    TypeRule {
        kind: Kind::Post,
        fields: &[BODY],
    },
    TypeRule {
        kind: Kind::Guide,
        fields: &[
            BODY,
            field("category", Input::Text, false, MAX_CATEGORY),
            field("order", Input::Number, false, MAX_ORDER as usize),
        ],
    },
    TypeRule {
        kind: Kind::HowTo,
        fields: &[
            field("steps", Input::Steps, true, MAX_STEPS),
            BODY_OPTIONAL,
            field("category", Input::Text, false, MAX_CATEGORY),
            field("order", Input::Number, false, MAX_ORDER as usize),
            field("minutes", Input::Number, false, MAX_MINUTES as usize),
            VIDEO_OPTIONAL,
        ],
    },
    TypeRule {
        kind: Kind::Video,
        fields: &[field("video", Input::Video, true, 0), BODY_OPTIONAL],
    },
    TypeRule {
        kind: Kind::Changelog,
        fields: &[field("release", Input::Text, true, MAX_RELEASE), BODY],
    },
    TypeRule {
        kind: Kind::Support,
        fields: &[field("category", Input::Text, true, MAX_CATEGORY), BODY],
    },
];

/// What is wrong with one field, and what to do about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Problem {
    /// The field: `title`, or `steps.2.title` for the second step's.
    pub field: String,
    pub message: String,
}

/// The site's files an item may name: its pictures and its video files.
#[derive(Debug, Clone, Default)]
pub struct Files {
    pub pictures: Vec<String>,
    pub videos: Vec<String>,
}
