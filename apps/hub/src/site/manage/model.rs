//! Cloud Admin › Site's wire types (`.ai/engine/patterns/api.md`) and what the hub keeps of them:
//! each public page's search title, description, share picture and whether search engines index
//! it, over the site's own words ([`Edits`]), and the search engines' verification codes. Inputs
//! refuse a field they do not know (G2); times are Unix seconds.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::site::content::schema::model::Section;

/// Cloud Admin › Site › Pages, where a refusal of a page's change leads back to.
pub const PAGES_PATH: &str = "/cloud/site/pages";
/// Cloud Admin › Site › Search, where a refusal of a verification code leads back to.
pub const SEARCH_PATH: &str = "/cloud/site/search";

/// The most characters a page's search title holds: what a search engine shows before it cuts it.
pub const TITLE_MAX: usize = 60;
/// The most characters a page's description holds.
pub const DESCRIPTION_MAX: usize = 160;

/// Each public page whose search words Cloud Admin › Site sets: the landing page, the site's own
/// pages (`content/<name>.md`) and the content's indexes (`crate::site::content::web`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum SitePage {
    Landing,
    Docs,
    About,
    Expert,
    Support,
    Privacy,
    Terms,
    Blog,
    Guides,
    Help,
    Videos,
    Changelog,
}

impl SitePage {
    /// Every page, in the order Cloud Admin lists them.
    pub const ALL: [SitePage; 12] = [
        SitePage::Landing,
        SitePage::About,
        SitePage::Expert,
        SitePage::Docs,
        SitePage::Support,
        SitePage::Privacy,
        SitePage::Terms,
        SitePage::Blog,
        SitePage::Guides,
        SitePage::Help,
        SitePage::Videos,
        SitePage::Changelog,
    ];

    /// Its name as kept, and for the site's own pages its file's (`content/<name>.md`).
    pub fn as_str(self) -> &'static str {
        match self {
            SitePage::Landing => "landing",
            SitePage::Docs => "docs",
            SitePage::About => "about",
            SitePage::Expert => "expert",
            SitePage::Support => "support",
            SitePage::Privacy => "privacy",
            SitePage::Terms => "terms",
            SitePage::Blog => "blog",
            SitePage::Guides => "guides",
            SitePage::Help => "help",
            SitePage::Videos => "videos",
            SitePage::Changelog => "changelog",
        }
    }

    pub fn parse(text: &str) -> Option<SitePage> {
        SitePage::ALL.into_iter().find(|page| page.as_str() == text)
    }

    /// Its address on the site: `/`, `/docs`, `/blog`…
    pub fn path(self) -> String {
        match self {
            SitePage::Landing => "/".to_string(),
            page => format!("/{}", page.as_str()),
        }
    }

    /// The content section whose index this page is, if it is one.
    pub fn section(self) -> Option<Section> {
        Section::parse(self.as_str())
    }

    /// The index page of a content section.
    pub fn of_section(section: Section) -> SitePage {
        match section {
            Section::Blog => SitePage::Blog,
            Section::Guides => SitePage::Guides,
            Section::Videos => SitePage::Videos,
            Section::Changelog => SitePage::Changelog,
            Section::Help => SitePage::Help,
        }
    }

    /// One of the site's own pages (`content/<name>.md`, `site::PAGES`), by its name.
    pub fn of_site_page(name: &str) -> Option<SitePage> {
        SitePage::parse(name).filter(|page| *page != SitePage::Landing && page.section().is_none())
    }
}

/// What staff set for one page, over the site's words: a field left out is the site's own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PageEdit {
    pub page: SitePage,
    /// The page's whole title as search engines and share cards show it: the site's name is not
    /// added after it.
    pub title: Option<String>,
    pub description: Option<String>,
    /// The picture its share card shows: one of the site's pictures, by its name.
    pub image: Option<String>,
    /// Whether search engines may index it: when not, it carries `noindex` and leaves the sitemap.
    pub indexed: bool,
    /// Who set it last: their account.
    pub changed_by: String,
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub changed_at: i64,
}

/// The meta tag each search engine reads its site verification code from.
pub const GOOGLE_TAG: &str = "google-site-verification";
pub const BING_TAG: &str = "msvalidate.01";

/// Everything staff set for the site's search presence: what each page's head, the sitemap and the
/// landing page's verification tags read. Nothing set is the site's own words, everywhere.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Edits {
    pub pages: Vec<PageEdit>,
    pub google: Option<String>,
    pub bing: Option<String>,
}

impl Edits {
    /// What staff set for `page`, if they did.
    pub fn page(&self, page: SitePage) -> Option<&PageEdit> {
        self.pages.iter().find(|edit| edit.page == page)
    }

    /// Whether search engines may index `page`.
    pub fn indexed(&self, page: SitePage) -> bool {
        self.page(page).is_none_or(|edit| edit.indexed)
    }

    /// The landing page's verification tags, as (meta name, code).
    pub fn verification(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        if let Some(code) = &self.google {
            out.push((GOOGLE_TAG, code.clone()));
        }
        if let Some(code) = &self.bing {
            out.push((BING_TAG, code.clone()));
        }
        out
    }
}

/// One page's words for search: as the site writes them, or as the hub serves them now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PageWords {
    /// Its whole title, as its `<title>` and its share card say it.
    pub title: String,
    pub description: String,
    /// The picture its share card shows, by its name; none when the site has none.
    pub image: Option<String>,
}

/// One page as Cloud Admin › Site › Pages lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SitePageRow {
    pub page: SitePage,
    /// Its address on the site, as search engines show it.
    pub url: String,
    /// The site's own words: what "use the site's words" brings back.
    pub own: PageWords,
    /// What the hub serves now: staff's words over the site's.
    pub served: PageWords,
    /// Whether search engines may index it now.
    pub indexed: bool,
    /// What staff set, when they did.
    pub edit: Option<PageEdit>,
    /// Who set it, by their name (their account's id when they gave none).
    pub changed_by_name: Option<String>,
}

/// One of the site's pictures a page's card may show: its name, and where this hub serves it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SitePicture {
    pub name: String,
    pub url: String,
}

/// `site_pages_list`: every public page with its words for search, the pictures its card may
/// show, and the limits the words are held to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SitePagesAnswer {
    pub pages: Vec<SitePageRow>,
    pub pictures: Vec<SitePicture>,
    /// The site's name, as a share card shows it above the title.
    pub name: String,
    /// Where the site's pages are (`https://<domain>`).
    pub site: String,
    pub title_max: u32,
    pub description_max: u32,
    /// Whether this person may change them (`content:manage`).
    pub can_change: bool,
}

/// `site_page_save`: a page's search words. A title, description or picture left empty is the
/// site's own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct SitePageSave {
    pub page: SitePage,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    pub indexed: bool,
}

/// `site_page_restore`: a page back to the site's own words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct SitePageRef {
    pub page: SitePage,
}

/// What a page's change did, as the audit chain recorded it, and every page as it now is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SitePageChanged {
    pub recorded: String,
    pub answer: SitePagesAnswer,
}

/// One line of `/sitemap.xml`: an address, and the day it last changed where it says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SitemapLine {
    pub loc: String,
    pub lastmod: Option<String>,
}

/// The search engines' verification codes, as kept.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SiteVerification {
    /// Google Search Console's code (`google-site-verification`).
    pub google: Option<String>,
    /// Bing Webmaster Tools' code (`msvalidate.01`).
    pub bing: Option<String>,
}

/// One block of structured data a page carries, by its type, checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct StructuredData {
    /// Its schema.org type: `Organization`, `WebSite`, `HowTo`…
    pub kind: String,
    /// What it must carry and does not: a search engine ignores it without these.
    pub missing: Vec<String>,
    /// What it could carry and does not: a richer result with these.
    pub recommended: Vec<String>,
}

/// The structured data one page carries, as the hub writes its head now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct PageCheck {
    pub page: SitePage,
    pub url: String,
    /// Each block it carries, in the order it carries them.
    pub found: Vec<StructuredData>,
    /// The types this page should carry and does not (the landing page: `WebSite`, `Organization`).
    pub absent: Vec<String>,
    /// A block that is not readable structured data, in words.
    pub unreadable: Vec<String>,
    /// Nothing missing, nothing absent, nothing unreadable.
    pub passed: bool,
}

/// `site_search_get`: what search engines read of the site, as the hub serves it now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SiteSearchAnswer {
    /// The sitemap's pages, as `/sitemap.xml` lists them.
    pub sitemap: Vec<SitemapLine>,
    pub sitemap_url: String,
    /// `/robots.txt` as the site's address answers it.
    pub robots: String,
    pub robots_url: String,
    pub verification: SiteVerification,
    /// Each page's structured data, checked.
    pub checks: Vec<PageCheck>,
    /// Where the site's pages are (`https://<domain>`).
    pub site: String,
    /// Whether this person may change the codes (`content:manage`).
    pub can_change: bool,
}

/// `site_verification_set`: both codes as they should be; one left empty is removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
#[serde(deny_unknown_fields)]
pub struct SiteVerificationSet {
    #[serde(default)]
    pub google: Option<String>,
    #[serde(default)]
    pub bing: Option<String>,
}

/// What the change of the codes did, as the audit chain recorded it, and everything as it now is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct SiteSearchChanged {
    pub recorded: String,
    pub answer: SiteSearchAnswer,
}
