//! The content's one owner (G1): every item as the site serves it, the site's own files under the
//! hub's copies, and each change (save, publish or schedule, unpublish, delete, restore) checked,
//! written and put on the audit chain in one transaction.
//!
//! An item is the site's file (`content/<section>/<slug>.md`) until it is changed here; then the
//! hub's copy (`content_items`) is the one served, and restoring it serves the file again. Deleting
//! a site's item keeps a row that hides it. A hub with no accounts of its own has no store: it
//! serves the site's files as they are and refuses every change (`not_stored`).

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::{ContentPublish, ContentRef, ContentSave, Origin};
use super::schema::model::{Item, Section, Status};
use super::schema::service::{checked, parse_time, time_text};
use super::seed::model::Seeded;
use super::seed::service::{merged, seed_of};
use super::store::{self, Row};
use crate::engine::store::{Failed, Store, transaction};
use crate::site::Site;

/// One item as it stands: its fields, its state and where they come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub item: Item,
    pub status: Status,
    pub publish_at: Option<i64>,
    pub updated_at: i64,
    pub updated_by: Option<String>,
    pub origin: Origin,
    /// A site's item deleted here.
    pub removed: bool,
}

impl Entry {
    pub fn section(&self) -> Section {
        self.item.kind.section()
    }

    /// Whether the site serves it at `now`.
    pub fn live(&self, now: i64) -> bool {
        !self.removed && self.status.served(self.publish_at, now)
    }

    pub(crate) fn from_seed(seed: &Seeded) -> Self {
        Self {
            item: seed.item.clone(),
            status: seed.status,
            publish_at: seed.publish_at,
            updated_at: seed.updated_at,
            updated_by: None,
            origin: Origin::Site,
            removed: false,
        }
    }
}

/// The content of one hub: its store, when it keeps changes.
#[derive(Clone)]
pub struct Content {
    store: Option<Store>,
}

impl Content {
    pub fn new(store: Option<Store>) -> Self {
        Self { store }
    }

    /// This hub's content: its accounts' store, on a hub with accounts of its own.
    pub fn of(state: &crate::AppState) -> Self {
        Self::new(
            state
                .passkeys
                .as_ref()
                .map(|hub| hub.accounts().store().clone()),
        )
    }

    /// Whether this hub keeps changes.
    pub fn stored(&self) -> bool {
        self.store.is_some()
    }

    /// Every item: the hub's rows over the site's files, newest change first.
    pub async fn entries(&self, site: &Site) -> BridgeResult<Vec<Entry>> {
        let rows = match &self.store {
            Some(store) => transaction!(store, |connection| { Ok(store::all(connection).await?) })?,
            None => Vec::new(),
        };
        merged(site, rows)
    }

    /// What the site serves at `now`.
    pub async fn served(&self, site: &Site, now: i64) -> BridgeResult<Vec<Entry>> {
        let mut entries = self.entries(site).await?;
        entries.retain(|entry| entry.live(now));
        Ok(entries)
    }

    fn store(&self) -> BridgeResult<&Store> {
        self.store.as_ref().ok_or_else(|| {
            BridgeError::new(
                "not_stored",
                "This hub keeps no accounts of its own, so it serves the site's files as they are. Change them in the site directory.",
            )
        })
    }

    /// Write an item: a new one as a draft, or the item `was` names, its state kept. A slug moved
    /// to another leaves the old address empty (a site's file there is hidden). The words of what
    /// it did, as the audit chain has them.
    pub async fn save(
        &self,
        site: &Site,
        by: &str,
        input: &ContentSave,
        now: i64,
    ) -> BridgeResult<String> {
        let item = &input.item;
        checked(item, site)?;
        let store = self.store()?;
        let section = item.kind.section();
        let fields = encode(item)?;
        let recorded = format!(
            "Saved the {} {}/{}: {}",
            item.kind.as_str(),
            section.as_str(),
            item.slug,
            item.title
        );
        let was = input.was.clone();
        transaction!(store, |connection| {
            let rows = store::all(connection).await?;
            let entries = merged(site, rows.clone())?;
            let find = |section: Section, slug: &str| {
                entries
                    .iter()
                    .find(|entry| entry.section() == section && entry.item.slug == slug)
            };
            let taken = |slug: &str| {
                find(section, slug).is_some()
                    || rows
                        .iter()
                        .any(|row| row.section == section.as_str() && row.slug == slug)
            };
            let (status, publish_at, created) = match &was {
                None => {
                    if taken(&item.slug) {
                        return Err(slug_taken(section, &item.slug).into());
                    }
                    (Status::Draft, None, None)
                }
                Some(old) => {
                    let Some(entry) = find(old.section, &old.slug) else {
                        return Err(missing(old).into());
                    };
                    let moved = old.section != section || old.slug != item.slug;
                    if moved && taken(&item.slug) {
                        return Err(slug_taken(section, &item.slug).into());
                    }
                    if moved {
                        vacate(connection, site, old, by, now).await?;
                    }
                    let created = rows
                        .iter()
                        .find(|row| row.section == old.section.as_str() && row.slug == old.slug)
                        .filter(|_| !moved)
                        .map(|row| (row.created_by.clone(), row.created_at));
                    (entry.status, entry.publish_at, created)
                }
            };
            let (created_by, created_at) = created.unwrap_or_else(|| (by.to_string(), now));
            store::put(
                connection,
                &Row {
                    section: section.as_str().into(),
                    slug: item.slug.clone(),
                    kind: item.kind.as_str().into(),
                    fields: fields.clone(),
                    status: status.as_str().into(),
                    publish_at,
                    removed: false,
                    created_by,
                    created_at,
                    updated_by: by.into(),
                    updated_at: now,
                },
            )
            .await?;
            audit(store, connection, by, "content.saved", &recorded, now).await
        })?;
        Ok(recorded)
    }

    /// An item out now, or scheduled for `at` when that is later. It must pass the check now.
    pub async fn publish(
        &self,
        site: &Site,
        by: &str,
        input: &ContentPublish,
        now: i64,
    ) -> BridgeResult<String> {
        let at = match input.at.as_deref() {
            None => None,
            Some(text) => Some(parse_time(text).ok_or_else(|| {
                BridgeError::new(
                    "invalid_time",
                    format!("{text:?} is not a time: give it as 2026-12-24T09:00:00Z."),
                )
            })?),
        };
        let target = ContentRef {
            section: input.section,
            slug: input.slug.clone(),
        };
        self.change(site, by, &target, now, |entry| {
            checked(&entry.item, site)?;
            Ok(match at {
                Some(at) if at > now => (Status::Scheduled, Some(at), "content.scheduled"),
                Some(at) => (Status::Published, Some(at), "content.published"),
                None => (
                    Status::Published,
                    entry
                        .publish_at
                        .filter(|at| entry.status == Status::Published && *at <= now)
                        .or(Some(now)),
                    "content.published",
                ),
            })
        })
        .await
    }

    /// An item back to a draft: off the site. A time it was scheduled for is dropped.
    pub async fn unpublish(
        &self,
        site: &Site,
        by: &str,
        target: &ContentRef,
        now: i64,
    ) -> BridgeResult<String> {
        self.change(site, by, target, now, |entry| {
            let kept = entry.publish_at.filter(|at| *at <= now);
            Ok((Status::Draft, kept, "content.unpublished"))
        })
        .await
    }

    /// One state change of an existing item, written as the hub's copy and audited.
    async fn change(
        &self,
        site: &Site,
        by: &str,
        target: &ContentRef,
        now: i64,
        decide: impl Fn(&Entry) -> BridgeResult<(Status, Option<i64>, &'static str)>,
    ) -> BridgeResult<String> {
        let store = self.store()?;
        transaction!(store, |connection| {
            let rows = store::all(connection).await?;
            let entries = merged(site, rows.clone())?;
            let Some(entry) = entries
                .iter()
                .find(|entry| entry.section() == target.section && entry.item.slug == target.slug)
            else {
                return Err(missing(target).into());
            };
            if entry.removed {
                return Err(missing(target).into());
            }
            let (status, publish_at, event) = decide(entry)?;
            let row = rows
                .iter()
                .find(|row| row.section == target.section.as_str() && row.slug == target.slug);
            store::put(
                connection,
                &Row {
                    section: target.section.as_str().into(),
                    slug: target.slug.clone(),
                    kind: entry.item.kind.as_str().into(),
                    fields: encode(&entry.item)?,
                    status: status.as_str().into(),
                    publish_at,
                    removed: false,
                    created_by: row.map_or_else(|| by.to_string(), |row| row.created_by.clone()),
                    created_at: row.map_or(now, |row| row.created_at),
                    updated_by: by.into(),
                    updated_at: now,
                },
            )
            .await?;
            let when = match (status, publish_at) {
                (Status::Scheduled, Some(at)) => {
                    format!(" for {}", time_text(at))
                }
                _ => String::new(),
            };
            let recorded = format!(
                "{} the {} {}/{}{when}: {}",
                match event {
                    "content.published" => "Published",
                    "content.scheduled" => "Scheduled",
                    _ => "Unpublished",
                },
                entry.item.kind.as_str(),
                target.section.as_str(),
                target.slug,
                entry.item.title
            );
            audit(store, connection, by, event, &recorded, now).await?;
            Ok(recorded)
        })
    }

    /// Delete an item: the hub's own is gone; a site's file is hidden until it is restored.
    pub async fn delete(
        &self,
        site: &Site,
        by: &str,
        target: &ContentRef,
        now: i64,
    ) -> BridgeResult<String> {
        let store = self.store()?;
        transaction!(store, |connection| {
            let entries = merged(site, store::all(connection).await?)?;
            let Some(entry) = entries
                .iter()
                .find(|entry| entry.section() == target.section && entry.item.slug == target.slug)
                .filter(|entry| !entry.removed)
            else {
                return Err(missing(target).into());
            };
            vacate(connection, site, target, by, now).await?;
            let recorded = format!(
                "Deleted the {} {}/{}: {}",
                entry.item.kind.as_str(),
                target.section.as_str(),
                target.slug,
                entry.item.title
            );
            audit(store, connection, by, "content.deleted", &recorded, now).await?;
            Ok(recorded)
        })
    }

    /// Serve the site's own file of an item again: the hub's copy, or the row that hid it, goes.
    pub async fn restore(
        &self,
        site: &Site,
        by: &str,
        target: &ContentRef,
        now: i64,
    ) -> BridgeResult<String> {
        let store = self.store()?;
        let Some(seed) = seed_of(site, target.section, &target.slug) else {
            return Err(BridgeError::new(
                "no_site_file",
                format!(
                    "The site has no file for {}/{}, so there is nothing to go back to.",
                    target.section.as_str(),
                    target.slug
                ),
            ));
        };
        let recorded = format!(
            "Restored the site's file of {}/{}: {}",
            target.section.as_str(),
            target.slug,
            seed.item.title
        );
        transaction!(store, |connection| {
            if !store::delete(connection, target.section.as_str(), &target.slug).await? {
                return Err(BridgeError::new(
                    "nothing_to_restore",
                    "The site's own file is already the one served.",
                )
                .into());
            }
            audit(store, connection, by, "content.restored", &recorded, now).await
        })?;
        Ok(recorded)
    }
}

/// Leave `at` empty: the hub's row goes, and a site's file there is hidden.
async fn vacate(
    connection: &mut sqlx::AnyConnection,
    site: &Site,
    at: &ContentRef,
    by: &str,
    now: i64,
) -> Result<(), Failed> {
    match seed_of(site, at.section, &at.slug) {
        Some(seed) => {
            store::put(
                connection,
                &Row {
                    section: at.section.as_str().into(),
                    slug: at.slug.clone(),
                    kind: seed.item.kind.as_str().into(),
                    fields: encode(&seed.item)?,
                    status: seed.status.as_str().into(),
                    publish_at: seed.publish_at,
                    removed: true,
                    created_by: by.into(),
                    created_at: now,
                    updated_by: by.into(),
                    updated_at: now,
                },
            )
            .await?;
        }
        None => {
            store::delete(connection, at.section.as_str(), &at.slug).await?;
        }
    }
    Ok(())
}

/// The change on the hub's audit chain (its home tenant's), in the transaction that makes it.
async fn audit(
    store: &Store,
    connection: &mut sqlx::AnyConnection,
    by: &str,
    event: &str,
    detail: &str,
    now: i64,
) -> Result<(), Failed> {
    let home = crate::identity::accounts::tenants::home_in(connection).await?;
    store.scope(connection, &home).await?;
    let now = u64::try_from(now).unwrap_or(0);
    crate::identity::accounts::tenants::record_in(connection, &home, by, event, detail, now).await
}

fn encode(item: &Item) -> Result<String, BridgeError> {
    serde_json::to_string(item).map_err(|e| BridgeError::new("content_damaged", e.to_string()))
}

fn missing(target: &ContentRef) -> BridgeError {
    BridgeError::new(
        "item_not_found",
        format!(
            "There is no item {}/{}; it may have been renamed or deleted. Read the list again.",
            target.section.as_str(),
            target.slug
        ),
    )
}

fn slug_taken(section: Section, slug: &str) -> BridgeError {
    BridgeError::new(
        "slug_taken",
        format!(
            "/{}/{slug} is another item's address (a deleted site's item keeps it until it is restored). Choose another slug.",
            section.as_str()
        ),
    )
}
