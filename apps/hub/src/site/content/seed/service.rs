//! The site's own files under the hub's rows: every item as it stands (`merged`), the site's
//! pictures and videos an item may name (`files`), the files the site's items name so the site
//! serves them (`files_named`), and the check of the site's items and the content pages' words when
//! the site is read (`check_site`).

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::Seeded;
use crate::site::Site;
use crate::site::content::model::Origin;
use crate::site::content::schema::model::{Files, Item, Section, Status};
use crate::site::content::schema::service::problems;
use crate::site::content::service::Entry;
use crate::site::content::store::Row;

pub fn seed_of<'a>(site: &'a Site, section: Section, slug: &str) -> Option<&'a Seeded> {
    site.content
        .iter()
        .find(|seed| seed.item.kind.section() == section && seed.item.slug == slug)
}

/// The site's files under the hub's rows: a row hides or replaces the file of its section and
/// slug. A row whose fields do not decode refuses (`content_damaged`), never shown as nothing.
pub fn merged(site: &Site, rows: Vec<Row>) -> BridgeResult<Vec<Entry>> {
    let mut out: Vec<Entry> = Vec::new();
    for seed in &site.content {
        let section = seed.item.kind.section();
        let row = rows
            .iter()
            .find(|row| row.section == section.as_str() && row.slug == seed.item.slug);
        if row.is_none() {
            out.push(Entry::from_seed(seed));
        } else if row.is_some_and(|row| row.removed) {
            out.push(Entry {
                removed: true,
                ..Entry::from_seed(seed)
            });
        }
    }
    for row in rows {
        if row.removed {
            continue;
        }
        let damaged = |why: String| {
            BridgeError::new(
                "content_damaged",
                format!(
                    "The kept item {}/{} cannot be read: {why}",
                    row.section, row.slug
                ),
            )
        };
        let item: Item = serde_json::from_str(&row.fields).map_err(|e| damaged(e.to_string()))?;
        let status = Status::parse(&row.status).ok_or_else(|| damaged(row.status.clone()))?;
        let seeded = seed_of(site, item.kind.section(), &item.slug).is_some();
        out.push(Entry {
            item,
            status,
            publish_at: row.publish_at,
            updated_at: row.updated_at,
            updated_by: Some(row.updated_by),
            origin: if seeded { Origin::Edited } else { Origin::Hub },
            removed: false,
        });
    }
    out.sort_by(|a, b| {
        b.updated_at
            .cmp(&a.updated_at)
            .then_with(|| a.section().cmp(&b.section()))
            .then_with(|| a.item.slug.cmp(&b.item.slug))
    });
    Ok(out)
}

/// The site's pictures and video files an item may name: those it serves.
pub fn files(site: &Site) -> Files {
    let mut files = Files::default();
    for (name, asset) in &site.assets {
        if asset.mime.starts_with("image/") && asset.mime != "image/x-icon" {
            files.pictures.push(name.clone());
        } else if asset.mime.starts_with("video/") {
            files.videos.push(name.clone());
        }
    }
    files
}

/// Every file of the site's assets its items name: what the site must serve for them.
pub fn files_named(content: &[Seeded]) -> Vec<String> {
    let mut out = Vec::new();
    for seed in content {
        let item = &seed.item;
        out.extend(item.share_image.iter().cloned());
        out.extend(item.steps.iter().filter_map(|step| step.image.clone()));
        out.extend(item.video.iter().filter_map(|video| video.file.clone()));
        out.extend(crate::site::content::web::markdown::pictures_in(&item.body));
    }
    out.sort();
    out.dedup();
    out
}

/// The site's items and the content pages' words, checked when the site is read: an item with a
/// problem, or copy that does not draw, stops the start with its file and what to fix.
pub fn check_site(site: &Site) -> Result<(), String> {
    let files = files(site);
    let mut errors = Vec::new();
    for seed in &site.content {
        for problem in problems(&seed.item, &files) {
            errors.push(format!(
                "{}: {}: {}",
                seed.file, problem.field, problem.message
            ));
        }
    }
    errors.extend(crate::site::content::web::check(site));
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}
