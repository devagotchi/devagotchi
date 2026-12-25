//! A step's links, made into addresses a person clicks. A `ref` is a catalog entry's link
//! (`catalog:<kind>/<entry>#<link-id>`, the entry possibly an input such as `{dns_provider}`), a
//! page the plan itself names (`setup:<id>`), an input's value (`input:<id>`: the claim link) or a
//! repository file (`file:<path>`); a `route` is a page of the hub being set up, under the hub's own
//! address once the install has given it. A link that cannot be made yet says why, in the view,
//! rather than pointing anywhere else.

use std::collections::BTreeMap;

use serde::Serialize;

use super::{LinkSpec, Purpose, SetupLink, command};

/// A catalog link, as the catalog states it: an address, or words where no address helps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogLink {
    At {
        url: String,
        /// The vendor's own page that says how, when it has one.
        docs: Option<String>,
    },
    /// No page makes it (any SMTP server's account): what to do instead, in the catalog's words.
    Words(String),
}

/// Where the catalog's links come from: `kind`, the entry's id and the link's id.
pub trait Catalog: Send + Sync {
    fn link(&self, kind: &str, entry: &str, id: &str) -> Result<CatalogLink, String>;
}

/// The provider catalog this build carries (`devagotchi_providers`): an entry's own link, or for
/// `create` its credentials page (`Provider::link_url`). A credentials page that is only the
/// entry's own website (an SMTP server's standard, not a vendor's page) makes nothing: the view
/// gives the entry's steps in words instead.
pub struct ProviderCatalog;

impl Catalog for ProviderCatalog {
    fn link(&self, kind: &str, entry: &str, id: &str) -> Result<CatalogLink, String> {
        let parsed = devagotchi_providers::Kind::parse(kind)
            .ok_or_else(|| format!("the catalog has no kind {kind:?}"))?;
        let provider = devagotchi_providers::find(parsed, entry)
            .ok_or_else(|| format!("the catalog has no {kind} entry {entry:?}"))?;
        let url = provider
            .link_url(id)
            .ok_or_else(|| format!("the catalog has no link {id:?} for {kind}/{entry}"))?;
        let own = provider.links.get(id);
        if own.is_none() && url == provider.website {
            return Ok(CatalogLink::Words(provider.get_credentials.steps.join(" ")));
        }
        // Only the provider's own site: never a shortener or another site's redirect.
        let on = devagotchi_providers::registered(url);
        if !on
            .as_ref()
            .is_some_and(|domain| provider.hosts().contains(domain))
        {
            return Err(format!(
                "the catalog's link {id:?} for {kind}/{entry} is not on the provider's own site"
            ));
        }
        Ok(CatalogLink::At {
            url: url.to_string(),
            docs: own
                .map(|link| link.docs.clone())
                .or_else(|| provider.verification.docs.first().cloned()),
        })
    }
}

/// What a link is made from, besides the plan's words.
pub struct Context<'a> {
    pub catalog: &'a dyn Catalog,
    /// The plan's own pages (`setup:<id>`).
    pub setup: &'a BTreeMap<String, SetupLink>,
    /// The run's inputs that may be shown (never a secret).
    pub inputs: &'a BTreeMap<String, String>,
    /// The hub's own address, once known.
    pub hub: Option<&'a str>,
    /// The repository a `file:` ref is read in (this build's `repository`).
    pub repository: &'a str,
}

/// One link as the view shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Link {
    pub purpose: Purpose,
    pub label: String,
    /// The address to open; absent when it cannot be made yet, with `unavailable` saying why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub docs: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable: Option<String>,
    /// No page does it: what to do instead, in words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
}

/// What a ref is made into.
enum Made {
    At(String, Option<String>),
    Words(String),
}

fn https(url: String, what: &str) -> Result<String, String> {
    if url.starts_with("https://") {
        Ok(url)
    } else {
        Err(format!("{what} is not an https address"))
    }
}

/// `spec` made into a link.
pub fn resolve(spec: &LinkSpec, context: &Context<'_>) -> Link {
    let made: Result<Made, String> = match (&spec.reference, &spec.route) {
        (Some(reference), None) => by_ref(reference, context),
        (None, Some(route)) => match context.hub {
            Some(hub) if route.starts_with('/') && !route.starts_with("//") => Ok(Made::At(
                format!("{}{route}", hub.trim_end_matches('/')),
                None,
            )),
            Some(_) => Err(format!("{route:?} is not a page of the hub")),
            None => Err("Its address is known once the install has run.".to_string()),
        },
        _ => Err("The plan names neither a ref nor a route.".to_string()),
    };
    let mut link = Link {
        purpose: spec.purpose,
        label: spec.label.clone(),
        url: None,
        docs: None,
        unavailable: None,
        instead: None,
    };
    match made {
        Ok(Made::At(url, docs)) => {
            link.url = Some(url);
            link.docs = docs;
        }
        Ok(Made::Words(words)) => link.instead = Some(words),
        Err(why) => link.unavailable = Some(why),
    }
    link
}

fn by_ref(reference: &str, context: &Context<'_>) -> Result<Made, String> {
    let (form, rest) = reference
        .split_once(':')
        .ok_or_else(|| format!("{reference:?} names no kind of ref"))?;
    match form {
        "catalog" => {
            let (path, id) = rest
                .split_once('#')
                .ok_or_else(|| format!("{reference:?} names no link id after #"))?;
            let (kind, entry) = path
                .split_once('/')
                .ok_or_else(|| format!("{reference:?} names no entry after its kind"))?;
            // An entry may be an input (`{dns_provider}`): known once the operator has said it.
            let entry = command::fill(entry, context.inputs, str::to_string).map_err(|_| {
                "It is known once the operator has answered the questions.".to_string()
            })?;
            if [kind, entry.as_str(), id]
                .iter()
                .any(|part| part.is_empty())
            {
                return Err(format!("{reference:?} has an empty part"));
            }
            match context.catalog.link(kind, &entry, id)? {
                CatalogLink::At { url, docs } => {
                    // A catalog link may name the service's own domain (`{domain}`).
                    let url =
                        command::fill(&url, context.inputs, str::to_string).map_err(|_| {
                            "It is known once the operator has said the domain.".to_string()
                        })?;
                    Ok(Made::At(https(url, reference)?, docs))
                }
                CatalogLink::Words(words) => Ok(Made::Words(words)),
            }
        }
        "setup" => {
            let found = context
                .setup
                .get(rest)
                .ok_or_else(|| format!("the plan has no page {rest:?}"))?;
            Ok(Made::At(
                https(found.url.clone(), reference)?,
                found.docs.clone(),
            ))
        }
        "input" => {
            let value =
                context.inputs.get(rest).cloned().ok_or_else(|| {
                    "It is known once the step that makes it has run.".to_string()
                })?;
            if value.starts_with("https://") || value.starts_with("http://") {
                Ok(Made::At(value, None))
            } else {
                Err(format!("{rest} is not an address"))
            }
        }
        "file" => {
            let ok = !rest.is_empty()
                && !rest.starts_with('/')
                && !rest.split('/').any(|part| part == ".." || part.is_empty());
            if !ok {
                return Err(format!("{reference:?} is not a file of the repository"));
            }
            Ok(Made::At(
                format!(
                    "{}/blob/main/{rest}",
                    context.repository.trim_end_matches('/')
                ),
                None,
            ))
        }
        other => Err(format!("{other:?} is not a kind of ref this build reads")),
    }
}

/// The hub's own address from the claim link the install printed: its scheme, host and port.
pub fn hub_of(claim_url: &str) -> Option<String> {
    let (scheme, rest) = claim_url.split_once("://")?;
    if scheme != "https" && scheme != "http" {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next()?;
    (!host.is_empty() && !host.contains('@')).then(|| format!("{scheme}://{host}"))
}
