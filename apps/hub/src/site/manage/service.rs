//! Cloud Admin › Site's one owner (G1): what staff set for the site's search presence, read for
//! every public page, and each change (a page's words saved, a page back to the site's words, the
//! verification codes) checked, written and put on the audit chain in one transaction.
//!
//! A page says what the site's files say until it is changed here; then its row is served over
//! them, and restoring it serves the site's words again. A hub with no accounts of its own has no
//! store: it serves the site's words as they are and refuses every change (`not_stored`).

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::model::{
    DESCRIPTION_MAX, Edits, PageEdit, SitePage, SitePageSave, SiteVerificationSet, TITLE_MAX,
};
use super::store;
use crate::engine::store::{Failed, Store, transaction};
use crate::site::Site;
use crate::site::discovery::{Meta, whole_title};

/// What staff set for one hub's site: its store, when it keeps changes.
#[derive(Clone)]
pub struct Manage {
    store: Option<Store>,
}

impl Manage {
    pub fn new(store: Option<Store>) -> Self {
        Self { store }
    }

    /// This hub's: its accounts' store, on a hub with accounts of its own.
    pub fn of(state: &crate::AppState) -> Self {
        Self::new(
            state
                .passkeys
                .as_ref()
                .map(|hub| hub.accounts().store().clone()),
        )
    }

    /// Everything staff set; nothing on a hub that keeps nothing.
    pub async fn edits(&self) -> BridgeResult<Edits> {
        let Some(store) = &self.store else {
            return Ok(Edits::default());
        };
        transaction!(store, |connection| {
            let pages = store::pages_in(connection).await?;
            let mut edits = Edits {
                pages,
                ..Edits::default()
            };
            for (engine, code) in store::verifications_in(connection).await? {
                match engine.as_str() {
                    "google" => edits.google = Some(code),
                    "bing" => edits.bing = Some(code),
                    _ => {}
                }
            }
            Ok(edits)
        })
    }

    fn store(&self) -> BridgeResult<&Store> {
        self.store.as_ref().ok_or_else(|| {
            BridgeError::new(
                "not_stored",
                "This hub keeps no accounts of its own, so it serves the site's words as they are. Change them in the site directory.",
            )
        })
    }

    /// Keep a page's search words, checked: a title of at most [`TITLE_MAX`] characters, a
    /// description of at most [`DESCRIPTION_MAX`], a picture of the site's own. The words of what
    /// it did, as the audit chain has them.
    pub async fn save(
        &self,
        site: &Site,
        by: &str,
        input: &SitePageSave,
        now: i64,
    ) -> BridgeResult<String> {
        let edit = PageEdit {
            page: input.page,
            title: words(
                input.title.as_deref(),
                TITLE_MAX,
                "title_too_long",
                "search title",
            )?,
            description: words(
                input.description.as_deref(),
                DESCRIPTION_MAX,
                "description_too_long",
                "description",
            )?,
            image: picture(site, input.image.as_deref())?,
            indexed: input.indexed,
            changed_by: by.to_string(),
            changed_at: now,
        };
        let store = self.store()?;
        let recorded = saved_words(&edit);
        transaction!(store, |connection| {
            store::page_put_in(connection, &edit).await?;
            audit(store, connection, by, "site.page_saved", &recorded, now).await
        })?;
        Ok(recorded)
    }

    /// A page back to the site's own words: its row goes.
    pub async fn restore(&self, by: &str, page: SitePage, now: i64) -> BridgeResult<String> {
        let store = self.store()?;
        let recorded = format!("Gave {} the site's own words for search again", page.path());
        transaction!(store, |connection| {
            if !store::page_delete_in(connection, page).await? {
                return Err(BridgeError::new(
                    "nothing_to_restore",
                    "This page already says what the site's own files say.",
                )
                .into());
            }
            audit(store, connection, by, "site.page_restored", &recorded, now).await
        })?;
        Ok(recorded)
    }

    /// Keep both search engines' codes as given: one left empty is removed. Each is checked as the
    /// short token it is (a meta tag pasted whole gives its `content`).
    pub async fn verify(
        &self,
        by: &str,
        input: &SiteVerificationSet,
        now: i64,
    ) -> BridgeResult<String> {
        let google = code(input.google.as_deref(), Engine::Google)?;
        let bing = code(input.bing.as_deref(), Engine::Bing)?;
        let store = self.store()?;
        let said = |code: &Option<String>, name: &str| match code {
            Some(_) => format!("the {name} code set"),
            None => format!("no {name} code"),
        };
        let recorded = format!(
            "Changed the search engines' verification: {}, {}",
            said(&google, "Google Search Console"),
            said(&bing, "Bing Webmaster Tools")
        );
        transaction!(store, |connection| {
            for (engine, code) in [("google", &google), ("bing", &bing)] {
                match code {
                    Some(code) => {
                        store::verification_put_in(connection, engine, code, by, now).await?;
                    }
                    None => {
                        store::verification_delete_in(connection, engine).await?;
                    }
                }
            }
            audit(
                store,
                connection,
                by,
                "site.verification_changed",
                &recorded,
                now,
            )
            .await
        })?;
        Ok(recorded)
    }
}

/// A page's head as served: its own words (`own_title`, the site's name not yet after it;
/// `own_description`, empty for the product's), with what staff set over them. Every public page's
/// head and Cloud Admin's answers are made by this one function.
pub fn meta(
    site: &Site,
    page: SitePage,
    own_title: &str,
    own_description: &str,
    edits: &Edits,
) -> Meta {
    let edit = edits.page(page);
    Meta {
        path: page.path(),
        title: edit
            .and_then(|edit| edit.title.clone())
            .unwrap_or_else(|| whole_title(site, own_title)),
        description: edit
            .and_then(|edit| edit.description.clone())
            .unwrap_or_else(|| own_description.to_string()),
        noindex: !edits.indexed(page),
        image: edit.and_then(|edit| edit.image.clone()),
        ..Meta::default()
    }
}

/// A page's saved words, as the audit chain says them.
fn saved_words(edit: &PageEdit) -> String {
    let mut parts = Vec::new();
    if let Some(title) = &edit.title {
        parts.push(format!("title {title:?}"));
    }
    if let Some(description) = &edit.description {
        parts.push(format!("description {description:?}"));
    }
    if let Some(image) = &edit.image {
        parts.push(format!("picture {image}"));
    }
    parts.push(if edit.indexed {
        "indexed".to_string()
    } else {
        "not indexed".to_string()
    });
    format!(
        "Saved the search words of {}: {}",
        edit.page.path(),
        parts.join(", ")
    )
}

/// Words as kept: their spaces made one, none when empty; refused past `max` characters.
pub fn words(
    text: Option<&str>,
    max: usize,
    code: &str,
    what: &str,
) -> BridgeResult<Option<String>> {
    let Some(text) = text else {
        return Ok(None);
    };
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.is_empty() {
        return Ok(None);
    }
    let count = one_line.chars().count();
    if count > max {
        return Err(BridgeError::new(
            code,
            format!(
                "The {what} is {count} characters; it holds at most {max}, so a search engine shows it whole. Nothing was changed."
            ),
        ));
    }
    Ok(Some(one_line))
}

/// A picture as kept: one of the site's own, by its name; none when empty.
fn picture(site: &Site, name: Option<&str>) -> BridgeResult<Option<String>> {
    let Some(name) = name.map(str::trim).filter(|name| !name.is_empty()) else {
        return Ok(None);
    };
    let pictures = crate::site::content::seed::service::files(site).pictures;
    if pictures.iter().any(|picture| picture == name) {
        Ok(Some(name.to_string()))
    } else {
        Err(BridgeError::new(
            "unknown_picture",
            format!(
                "The site has no picture named {name:?}. Choose one of its pictures; nothing was changed."
            ),
        ))
    }
}

/// A search engine whose site verification code the landing page carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Google,
    Bing,
}

/// A verification code as kept: the token alone (from a meta tag pasted whole, its `content`),
/// checked as the token each engine gives; none when empty. Never markup.
pub fn code(text: Option<&str>, engine: Engine) -> BridgeResult<Option<String>> {
    let Some(text) = text.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    let token = match text.find("content=") {
        Some(at) if text.starts_with('<') => {
            let rest = &text[at + "content=".len()..];
            let quote = rest.chars().next().filter(|c| *c == '"' || *c == '\'');
            match quote {
                Some(quote) => rest[1..].split(quote).next().unwrap_or_default(),
                None => rest.split([' ', '/', '>']).next().unwrap_or_default(),
            }
        }
        _ => text,
    };
    let (ok, name, shape) = match engine {
        Engine::Google => (
            (10..=100).contains(&token.len())
                && token
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'),
            "Google Search Console",
            "letters, digits, - and _, as Search Console shows it",
        ),
        Engine::Bing => (
            token.len() == 32 && token.bytes().all(|b| b.is_ascii_hexdigit()),
            "Bing Webmaster Tools",
            "32 letters and digits (0 to 9 and A to F), as Bing Webmaster Tools shows it",
        ),
    };
    if !ok {
        return Err(BridgeError::new(
            "invalid_code",
            format!(
                "That is not a {name} code: paste only the code, {shape}. Nothing was changed."
            ),
        ));
    }
    Ok(Some(match engine {
        Engine::Google => token.to_string(),
        Engine::Bing => token.to_ascii_uppercase(),
    }))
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
