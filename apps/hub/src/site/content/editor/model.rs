//! The editor's wire types: an item as the form holds it and how its page would draw it
//! (`content_preview`), and the video composition's props (`content_video_props`, what
//! `render-how-to.sh` hands to Remotion as `--props=how-to.json`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::site::content::schema::model::{Item, Problem};

/// `content_video_props`: a how-to's steps as the video composition takes them
/// (`apps/turnkey-video`, the `HowTo` composition's props: `--props=<this file>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct VideoProps {
    /// The site's product, for the title card.
    pub brand: String,
    pub title: String,
    pub description: String,
    pub steps: Vec<VideoStep>,
    /// How long each step is on screen.
    pub seconds_per_step: u32,
    /// The file the render writes (`out/<slug>.mp4`).
    pub file: String,
}

/// One step on screen: its words, markup dropped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct VideoStep {
    pub title: String,
    pub text: String,
}

/// How long a step of the rendered video stays on screen.
pub const SECONDS_PER_STEP: u32 = 6;

/// `content_preview`'s input: an item as the form holds it, saved or not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct ContentDraft {
    pub item: Item,
}

/// `content_preview`: an item drawn as its page would draw it, and everything wrong with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct ContentPreview {
    /// Each field's problem; none means it can be saved and published.
    pub problems: Vec<Problem>,
    /// Its page's body as the site draws it: escaped by the hub, nothing in it runs.
    pub html: String,
    /// Where it will be.
    pub url: String,
}
