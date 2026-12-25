//! The content model's one check, and the forms its fields take: every problem an item has
//! (`problems`), each named at its field with what to do, and the refusal that lists them
//! (`checked`); a slug, a YouTube id and a time as the model reads them. No IO.

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::{
    Files, Item, Kind, MAX_AUTHOR, MAX_BODY, MAX_CATEGORY, MAX_DESCRIPTION, MAX_MINUTES, MAX_ORDER,
    MAX_RELEASE, MAX_SECONDS, MAX_SLUG, MAX_STEP_TEXT, MAX_STEPS, MAX_TAG, MAX_TAGS, MAX_TITLE,
    Problem,
};
use crate::site::Site;

/// Whether `text` is lowercase letters and digits in words joined by single `-`.
pub fn is_slug(text: &str) -> bool {
    !text.is_empty()
        && !text.starts_with('-')
        && !text.ends_with('-')
        && !text.contains("--")
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Whether `id` is a YouTube video id: 11 of `A-Z a-z 0-9 _ -`.
pub fn is_youtube_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Every problem `item` has, in field order: none means it may be kept and served.
pub fn problems(item: &Item, files: &Files) -> Vec<Problem> {
    let mut out = Vec::new();
    let mut say = |field: &str, message: String| {
        out.push(Problem {
            field: field.to_string(),
            message,
        });
    };
    let chars = |text: &str| text.chars().count();
    if !is_slug(&item.slug) || item.slug.len() > MAX_SLUG {
        say(
            "slug",
            format!(
                "Use lowercase letters, digits and single dashes, at most {MAX_SLUG} characters (how-to-connect)."
            ),
        );
    }
    for (name, value, max) in [
        ("title", &item.title, MAX_TITLE),
        ("description", &item.description, MAX_DESCRIPTION),
        ("author", &item.author, MAX_AUTHOR),
    ] {
        if value.trim().is_empty() {
            say(name, format!("Write the {name}."));
        } else if chars(value) > max {
            say(name, format!("Keep the {name} to {max} characters."));
        } else if value.contains(['\n', '\r']) {
            say(name, format!("Keep the {name} to one line."));
        }
    }
    if item.tags.len() > MAX_TAGS {
        say("tags", format!("Give it at most {MAX_TAGS} tags."));
    }
    for (n, tag) in item.tags.iter().enumerate() {
        if !is_slug(tag) || tag.len() > MAX_TAG {
            say(
                &format!("tags.{}", n + 1),
                format!(
                    "A tag is lowercase words joined by dashes, at most {MAX_TAG} characters, not {tag:?}."
                ),
            );
        }
        if item.tags[..n].contains(tag) {
            say(&format!("tags.{}", n + 1), format!("{tag} is there twice."));
        }
    }
    if let Some(image) = &item.share_image {
        picture(&mut say, "share_image", image, files);
    }
    let rule = item.kind.rule();
    let has = |name: &str| rule.fields.iter().find(|field| field.name == name);
    let kind = item.kind.as_str();
    let mut unused = |name: &str, set: bool| {
        if set && has(name).is_none() {
            say(name, format!("A {kind} has no {name}; leave it empty."));
        }
    };
    unused("category", item.category.is_some());
    unused("order", item.order.is_some());
    unused("release", item.release.is_some());
    unused("steps", !item.steps.is_empty());
    unused("minutes", item.minutes.is_some());
    unused("video", item.video.is_some());
    if let Some(body) = has("body") {
        if body.required && item.body.trim().is_empty() {
            say("body", "Write the text.".into());
        }
    }
    if item.body.len() > MAX_BODY {
        say("body", format!("Keep the text under {MAX_BODY} bytes."));
    }
    for (name, value, max) in [
        ("category", &item.category, MAX_CATEGORY),
        ("release", &item.release, MAX_RELEASE),
    ] {
        let Some(rule) = has(name) else { continue };
        match value.as_deref().map(str::trim) {
            None | Some("") if rule.required => say(name, format!("Give it a {name}.")),
            Some(text) if chars(text) > max => {
                say(name, format!("Keep the {name} to {max} characters."))
            }
            _ => {}
        }
    }
    if item.order.is_some_and(|order| order > MAX_ORDER) {
        say("order", format!("An order is 0 to {MAX_ORDER}."));
    }
    if item
        .minutes
        .is_some_and(|minutes| minutes == 0 || minutes > MAX_MINUTES)
    {
        say("minutes", format!("Minutes are 1 to {MAX_MINUTES}."));
    }
    if item.kind == Kind::HowTo {
        if item.steps.is_empty() {
            say("steps", "Give it its steps, in order.".into());
        }
        if item.steps.len() > MAX_STEPS {
            say("steps", format!("Keep it to {MAX_STEPS} steps."));
        }
    }
    let length = item.video.as_ref().and_then(|video| video.seconds);
    for (n, step) in item.steps.iter().enumerate() {
        let at = |what: &str| format!("steps.{}.{what}", n + 1);
        if step.title.trim().is_empty() || chars(&step.title) > MAX_TITLE {
            say(
                &at("title"),
                format!("Name the step, in at most {MAX_TITLE} characters."),
            );
        }
        if step.text.trim().is_empty() || chars(&step.text) > MAX_STEP_TEXT {
            say(
                &at("text"),
                format!("Say what to do, in at most {MAX_STEP_TEXT} characters."),
            );
        }
        if let Some(image) = &step.image {
            picture(&mut say, &at("image"), image, files);
        }
        match (step.start, step.end) {
            (None, None) => {}
            (Some(start), Some(end)) if start < end => {
                if item.video.is_none() {
                    say(
                        &at("start"),
                        "A part of the video needs the how-to's video; add it first.".into(),
                    );
                } else if length.is_some_and(|length| end > length) {
                    say(&at("end"), "It ends after the video does.".into());
                }
            }
            (Some(_), Some(_)) => say(&at("end"), "A part ends after it starts.".into()),
            _ => say(
                &at("start"),
                "Give both where the part starts and where it ends, or neither.".into(),
            ),
        }
    }
    if item.video.is_none() && has("video").is_some_and(|video| video.required) {
        say(
            "video",
            "Give the video: its YouTube id or one of the site's video files.".into(),
        );
    }
    if let Some(video) = &item.video {
        match (&video.youtube, &video.file) {
            (Some(id), None) if !is_youtube_id(id) => say(
                "video",
                format!(
                    "{id:?} is not a YouTube video id: the 11 characters after watch?v= in its address."
                ),
            ),
            (None, Some(file)) if !files.videos.contains(file) => say(
                "video",
                format!(
                    "{file} is not one of the site's video files ({}).",
                    list(&files.videos)
                ),
            ),
            (Some(_), None) | (None, Some(_)) => {}
            _ => say(
                "video",
                "Give the video's YouTube id or one of the site's video files, one of them.".into(),
            ),
        }
        if video
            .seconds
            .is_some_and(|seconds| seconds == 0 || seconds > MAX_SECONDS)
        {
            say(
                "video",
                format!("A video is 1 to {MAX_SECONDS} seconds long."),
            );
        }
    }
    out
}

fn picture(say: &mut impl FnMut(&str, String), field: &str, name: &str, files: &Files) {
    if !files.pictures.iter().any(|picture| picture == name) {
        say(
            field,
            format!(
                "{name} is not one of the site's pictures ({}).",
                list(&files.pictures)
            ),
        );
    }
}

fn list(names: &[String]) -> String {
    if names.is_empty() {
        "it has none yet: add one to the site's assets and to site.json's assets.media".into()
    } else {
        names.join(", ")
    }
}

/// `text` (`2026-12-21` or `2026-12-21T09:00:00Z`) as Unix seconds, or `None`.
pub fn parse_time(text: &str) -> Option<i64> {
    let text = text.trim();
    let full = if text.len() == 10 {
        format!("{text}T00:00:00Z")
    } else {
        text.to_string()
    };
    let at = devagotchi_contracts::parse_rfc3339(&full)?;
    let secs = at.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    i64::try_from(secs).ok()
}

/// Unix seconds as `2026-12-21T09:00:00Z`.
pub fn time_text(secs: i64) -> String {
    let at =
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(u64::try_from(secs).unwrap_or(0));
    let text = devagotchi_contracts::utc_rfc3339(at);
    // Whole seconds: `.000Z` dropped.
    match text.split_once('.') {
        Some((head, _)) => format!("{head}Z"),
        None => text,
    }
}

/// Refused with every problem, when `item` has any.
pub fn checked(item: &Item, site: &Site) -> BridgeResult<()> {
    let found = problems(item, &crate::site::content::seed::service::files(site));
    if found.is_empty() {
        return Ok(());
    }
    let each: Vec<String> = found
        .iter()
        .map(|problem| format!("{}: {}", problem.field, problem.message))
        .collect();
    Err(BridgeError::new(
        "invalid_item",
        format!("Fix these first; nothing was saved. {}", each.join(" ")),
    ))
}
