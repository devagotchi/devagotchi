//! The one owner of knowledge's rules: what a valid entry is ([`check`]), and the answer the
//! UI reads ([`answer`]).

use super::model::{DOMAINS, EntryFile, Kind, KnowledgeAnswer, KnowledgeEntry, KnowledgeFile};

/// The most entries a site holds.
pub const ENTRIES_MAX: usize = 2000;
/// The longest id.
pub const ID_MAX: usize = 80;
/// The longest title.
pub const TITLE_MAX: usize = 60;
/// The most references an entry has.
pub const REFS_MAX: usize = 4;

/// The longest text of each kind: a Tooltip holds one sentence, a factoid a few, a drop a
/// short paragraph.
pub const fn text_max(kind: Kind) -> usize {
    match kind {
        Kind::Term => 160,
        Kind::DidYouKnow => 280,
        Kind::Drop => 600,
    }
}

/// Every entry checked; the first that does not hold stops the site with its id and why.
pub fn check(file: &KnowledgeFile) -> Result<(), String> {
    if file.entries.len() > ENTRIES_MAX {
        return Err(format!(
            "content/knowledge.json holds {} entries; a site holds at most {ENTRIES_MAX}",
            file.entries.len()
        ));
    }
    for (id, entry) in &file.entries {
        check_entry(id, entry).map_err(|why| format!("content/knowledge.json {id}: {why}"))?;
    }
    Ok(())
}

/// `domain.topic.slug` split into its three parts, when `id` is one.
pub fn parts(id: &str) -> Option<(&str, &str, &str)> {
    let mut split = id.splitn(3, '.');
    let (domain, topic, slug) = (split.next()?, split.next()?, split.next()?);
    let segment = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    (segment(domain) && segment(topic) && segment(slug)).then_some((domain, topic, slug))
}

fn check_entry(id: &str, entry: &EntryFile) -> Result<(), String> {
    if id.len() > ID_MAX {
        return Err(format!("an id is at most {ID_MAX} characters"));
    }
    let Some((domain, _, _)) = parts(id) else {
        return Err("an id is <domain>.<topic>.<slug>, each part [a-z0-9-]".into());
    };
    if !DOMAINS.contains(&domain) {
        return Err(format!(
            "`{domain}` is not one of the hub's domains ({})",
            DOMAINS.join(", ")
        ));
    }
    let title = entry.title.as_deref().map(str::trim);
    match (entry.kind, title) {
        (Kind::Term | Kind::Drop, None | Some("")) => {
            return Err("a term and a drop have a title (the word, the heading)".into());
        }
        (_, Some(title)) if title.chars().count() > TITLE_MAX => {
            return Err(format!("a title is at most {TITLE_MAX} characters"));
        }
        _ => {}
    }
    let text = entry.text.trim();
    let max = text_max(entry.kind);
    if text.is_empty() {
        return Err("the text is empty".into());
    }
    if text.chars().count() > max {
        return Err(format!(
            "this kind's text is at most {max} characters; longer belongs in the docs, linked from refs"
        ));
    }
    if entry.kind == Kind::Term && !entry.refs.is_empty() {
        return Err(
            "a term is one sentence in a Tooltip, which holds no links: make it a drop".into(),
        );
    }
    if entry.refs.len() > REFS_MAX {
        return Err(format!("an entry has at most {REFS_MAX} references"));
    }
    for reference in &entry.refs {
        if reference.label.trim().is_empty() || reference.label.chars().count() > TITLE_MAX {
            return Err(format!(
                "a reference's label is 1 to {TITLE_MAX} characters"
            ));
        }
        if !crate::site::safe_href(&reference.href) {
            return Err(format!(
                "reference `{}`: href is a path, #anchor, https: or mailto:",
                reference.label
            ));
        }
    }
    match (&entry.kind, &entry.source) {
        (Kind::DidYouKnow, None) => {
            return Err("a did_you_know cites its source: an https URL in `source`".into());
        }
        (_, Some(source)) if !source.starts_with("https://") => {
            return Err("a source is an https URL".into());
        }
        _ => {}
    }
    Ok(())
}

/// Every entry, sorted by id, with its id split for the UI.
pub fn answer(file: &KnowledgeFile) -> KnowledgeAnswer {
    let entries = file
        .entries
        .iter()
        .filter_map(|(id, entry)| {
            let (domain, topic, _) = parts(id)?;
            Some(KnowledgeEntry {
                id: id.clone(),
                domain: domain.to_string(),
                topic: topic.to_string(),
                kind: entry.kind,
                title: entry.title.clone(),
                text: entry.text.trim().to_string(),
                refs: entry.refs.clone(),
                source: entry.source.clone(),
                level: entry.level,
            })
        })
        .collect();
    KnowledgeAnswer { entries }
}
