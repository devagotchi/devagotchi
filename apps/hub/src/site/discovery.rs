//! What search engines and AI agents read about a hub, made from its site and its public
//! URL, never written into the code: `/llms.txt` (the llmstxt.org format: `content/llms.md`)
//! and `/llms-full.txt` (that, with every public page inlined as Markdown), `/robots.txt`,
//! `/sitemap.xml`, and the head of every public page: its description, its canonical link,
//! its Open Graph and Twitter cards and, on the landing page, its JSON-LD
//! (`SoftwareApplication`, `FAQPage` for the questions it shows, `HowTo` for its steps, `WebSite`
//! and `Organization`) and the search engines' verification tags. What staff set in Cloud Admin ›
//! Site (`site::manage`) is over the site's words in each head and the sitemap.
//! The public pages' own addresses (canonical links, `og:url`, the JSON-LD's `url`s, the
//! sitemap, `/llms.txt`'s page links) are the site's: `https://<site.json product.domain>`
//! when the site names its marketing domain (`site_base`), else this hub's `public_url`. What
//! only the hub has (its MCP address, the one line that joins a machine, its assets) is
//! always at `public_url`. The four files answer on either host, each naming its own host's
//! files (`request_base`).

use serde_json::{Value, json};

use super::manage::model::{Edits, SitePage, SitemapLine};
use super::{Front, Site, text::Ctx, text::attr};

/// The public pages besides `/`, in the order `/llms-full.txt` inlines them.
pub const PAGES: [&str; 6] = ["docs", "about", "expert", "support", "privacy", "terms"];

/// What no crawler reads: the person's home, their projects and approvals, their notifications and Cloud Admin, accounts, their connected apps and connections, the page where a
/// person answers an AI's request, the feedback page, the operator, setup and offers links, sign-in and OAuth, the
/// API, joining and downloads, and the MCP and link endpoints.
pub const PRIVATE: [&str; 30] = [
    "/home",
    "/asks",
    "/agenticff",
    "/notify",
    "/welcome",
    "/cloud",
    "/account",
    "/apps",
    "/connections",
    "/input",
    "/feedback",
    "/ops/",
    "/operator",
    "/go/",
    "/offers/",
    "/oauth",
    "/api",
    "/join",
    "/dist",
    "/auth",
    "/approvals",
    "/claim",
    "/device",
    "/owner",
    "/passkey",
    "/machines",
    "/push",
    "/signed-out",
    "/mcp",
    "/link",
];

fn base(public_url: &str) -> &str {
    public_url.trim_end_matches('/')
}

/// Where the site's public pages live: its marketing domain over https when `site.json`
/// names one, else this hub's `public_url`.
pub fn site_base(site: &Site, public_url: &str) -> String {
    match site.info.product.domain.trim() {
        "" => base(public_url).to_string(),
        domain => format!("https://{}", domain.to_ascii_lowercase()),
    }
}

/// The base of the host a request named (`Host`): the site's marketing domain when it is
/// that, else this hub's `public_url`. Only ever one of those two: a request's `Host` picks
/// between them and is never echoed.
pub fn request_base(site: &Site, public_url: &str, host: Option<&str>) -> String {
    let domain = site.info.product.domain.trim();
    match host {
        Some(host) if !domain.is_empty() && host.trim().eq_ignore_ascii_case(domain) => {
            site_base(site, public_url)
        }
        _ => base(public_url).to_string(),
    }
}

/// `ctx` with what `content/llms.md` names: this hub's address (`{hub}`), where the site's
/// public pages live (`{site}`), the hub's MCP endpoint (`mcp`: on its own host when the
/// product has one), and the one line that joins a machine on each system (with `<code>`
/// where `machine_add`'s code goes).
pub fn llms_ctx<'a>(ctx: Ctx<'a>, public_url: &str, mcp: &str) -> Ctx<'a> {
    let hub = base(public_url);
    let join = |os: &str| crate::clients::mcp::join_line(hub, os, "<code>");
    let site = site_base(ctx.site, public_url);
    ctx.with("hub", hub)
        .with("site", site)
        .with("mcp", mcp.to_string())
        .with("join_linux", join("linux"))
        .with("join_windows", join("windows"))
        .with("join_docker", join("docker"))
        .with("join_server", join("server"))
        .with(
            "add_linux",
            crate::machines::join::http::add_line(hub, "linux", "<name>"),
        )
        .with(
            "add_windows",
            crate::machines::join::http::add_line(hub, "windows", "<name>"),
        )
}

/// `ctx` with what the MCP instructions name: this hub, its docs and its `/llms.txt`.
pub fn instructions_ctx<'a>(ctx: Ctx<'a>, public_url: &str) -> Ctx<'a> {
    let hub = base(public_url);
    ctx.with("hub", hub)
        .with("docs", format!("{hub}/docs"))
        .with("llms", format!("{hub}/llms.txt"))
}

/// `/llms.txt` on a hub of `kind` (`passkeys`, `hosted`, `nomen` or `other`).
pub fn llms_txt(site: &Site, public_url: &str, mcp: &str, kind: &str) -> String {
    site.llms
        .markdown(&llms_ctx(Ctx::new(site), public_url, mcp), &[kind])
}

/// `/llms-full.txt`: `/llms.txt`, then each public page as this hub shows it (`switch`:
/// `analytics` or `no-analytics`), under its own address.
pub fn llms_full_txt(
    site: &Site,
    public_url: &str,
    mcp: &str,
    kind: &str,
    switch: &str,
    retention_days: u32,
) -> String {
    let pages = site_base(site, public_url);
    let mut out = llms_txt(site, public_url, mcp, kind);
    for name in PAGES {
        let Some(page) = site.pages.get(name) else {
            continue;
        };
        let ctx = Ctx::new(site)
            .with("mcp", mcp.to_string())
            .with("updated", page.updated.clone())
            .with("retention_days", retention_days.to_string());
        out.push_str(&format!("\n---\n\n<{pages}/{name}>\n\n"));
        out.push_str(&page.markdown(&ctx, &[kind, switch]));
    }
    out
}

/// `/robots.txt` as the host at `own` (`request_base`) answers it: every crawler, AI
/// crawlers included, may read the public pages; none reads the private paths. It names
/// that host's sitemap and `/llms.txt`.
pub fn robots_txt(site: &Site, own: &str) -> String {
    let hub = base(own);
    let mut out = format!(
        "# {}: {hub}\n# {hub}/llms.txt\n\nUser-agent: *\nAllow: /\n",
        site.name()
    );
    for path in PRIVATE {
        out.push_str(&format!("Disallow: {path}\n"));
    }
    out.push_str(&format!("\nSitemap: {hub}/sitemap.xml\n"));
    out
}

/// The sitemap's pages: the public pages at the site's own addresses (`site_base`), with the date
/// each was last changed where it says, then `more` (the content's sections and items, each with
/// the day it last changed: `crate::site::content::web::feed::sitemap`); a page staff set not to be
/// indexed is left out (Cloud Admin › Site). `landing`: whether this hub serves a landing page at
/// `/` (one with no web sign-in sends `/` to its docs). `/sitemap.xml` and Cloud Admin › Site ›
/// Search both list these.
pub fn sitemap(
    site: &Site,
    public_url: &str,
    landing: bool,
    more: &[(String, String)],
    edits: &Edits,
) -> Vec<SitemapLine> {
    let hub = site_base(site, public_url);
    let line = |loc: String, lastmod: Option<String>| SitemapLine { loc, lastmod };
    let mut out = Vec::new();
    if landing {
        out.push(line(format!("{hub}/"), None));
    }
    for name in super::PAGES {
        if let Some(page) = site.pages.get(name) {
            out.push(line(format!("{hub}/{name}"), iso_date(&page.updated)));
        }
    }
    out.push(line(format!("{hub}/connect"), None));
    for (loc, lastmod) in more {
        out.push(line(loc.clone(), Some(lastmod.clone())));
    }
    let hidden: Vec<String> = SitePage::ALL
        .into_iter()
        .filter(|page| !edits.indexed(*page))
        .map(|page| format!("{hub}{}", page.path()))
        .collect();
    out.retain(|line| !hidden.contains(&line.loc));
    out
}

/// `/sitemap.xml` of `lines` (`sitemap`).
pub fn sitemap_xml(lines: &[SitemapLine]) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for line in lines {
        let lastmod = line
            .lastmod
            .as_ref()
            .map(|day| format!("<lastmod>{}</lastmod>", xml(day)))
            .unwrap_or_default();
        out.push_str(&format!(
            "  <url><loc>{}</loc>{lastmod}</url>\n",
            xml(&line.loc)
        ));
    }
    out.push_str("</urlset>\n");
    out
}

fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// `1 November 2026` as `2026-11-01`; `None` for anything else.
pub fn iso_date(text: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    let mut words = text.split_whitespace();
    let day: u32 = words.next()?.parse().ok()?;
    let month = words.next()?.to_lowercase();
    let month = MONTHS.iter().position(|m| *m == month)? + 1;
    let year: u32 = words.next()?.parse().ok()?;
    if words.next().is_some() || !(1..=31).contains(&day) || !(1000..=9999).contains(&year) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// What one public page tells search engines and link previews about itself.
#[derive(Debug, Clone, Default)]
pub struct Meta {
    /// Its path on the hub: `/`, `/docs`…
    pub path: String,
    /// Its whole title, as its `<title>` and its cards say it (`whole_title`).
    pub title: String,
    /// Its own description, or empty for the product's.
    pub description: String,
    /// Keep it out of search results (a hub nobody owns yet, a page staff set so).
    pub noindex: bool,
    /// The site's picture its cards show, by name, over the site's preview (Cloud Admin › Site).
    pub image: Option<String>,
    /// The search engines' site verification tags it carries, as (meta name, code).
    pub verify: Vec<(&'static str, String)>,
    pub json_ld: Vec<Value>,
}

/// A page's whole title from its own: the site's name after it.
pub fn whole_title(site: &Site, own: &str) -> String {
    format!("{own} · {}", site.name())
}

/// The head of a public page: its description, its canonical link and `og:url` at the
/// site's own address (`site_base`), Open Graph and Twitter cards (with its picture or the site's
/// preview, served by this hub, when it has one), its verification tags and its JSON-LD. The
/// JSON-LD is data, never run: the pages' CSP has no `script-src` and needs none for it.
pub fn head(site: &Site, public_url: &str, meta: &Meta) -> String {
    let hub = base(public_url);
    let url = format!("{}{}", site_base(site, public_url), meta.path);
    let title = meta.title.as_str();
    let description = if meta.description.is_empty() {
        site.info.product.description.as_str()
    } else {
        meta.description.as_str()
    };
    let mut out = String::new();
    let mut tag = |kind: &str, key: &str, value: &str| {
        if !value.is_empty() {
            out.push_str(&format!(
                "<meta {kind}=\"{key}\" content=\"{}\">",
                attr(value)
            ));
        }
    };
    tag("name", "description", description);
    if meta.noindex {
        tag("name", "robots", "noindex");
    }
    for (name, code) in &meta.verify {
        tag("name", name, code);
    }
    tag("property", "og:type", "website");
    tag("property", "og:site_name", site.name());
    tag("property", "og:title", title);
    tag("property", "og:description", description);
    tag("property", "og:url", &url);
    let picture = site
        .named(meta.image.as_ref())
        .or_else(|| site.named(site.info.assets.preview.as_ref()));
    if let Some(preview) = picture {
        tag("property", "og:image", &format!("{hub}{}", preview.url()));
        tag("property", "og:image:type", preview.mime);
        if let Some((width, height)) = preview.png_size() {
            tag("property", "og:image:width", &width.to_string());
            tag("property", "og:image:height", &height.to_string());
        }
    }
    tag(
        "name",
        "twitter:card",
        if picture.is_some() {
            "summary_large_image"
        } else {
            "summary"
        },
    );
    tag("name", "twitter:title", title);
    tag("name", "twitter:description", description);
    if let Some(preview) = picture {
        tag("name", "twitter:image", &format!("{hub}{}", preview.url()));
    }
    out.push_str(&format!("<link rel=\"canonical\" href=\"{}\">", attr(&url)));
    for data in &meta.json_ld {
        out.push_str(&format!(
            "<script type=\"application/ld+json\">{}</script>",
            json_in_html(data)
        ));
    }
    out
}

/// JSON safe inside `<script>`: no `<`, `>` or `&` that could end it or open a comment.
fn json_in_html(value: &Value) -> String {
    value
        .to_string()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}

/// The landing page's JSON-LD for `front`: the software always; its questions and its
/// steps only where the page shows them (a new hub shows only the claim).
pub fn landing_json_ld(site: &Site, front: Front, public_url: &str, mcp: &str) -> Vec<Value> {
    let hub = base(public_url);
    let pages = site_base(site, public_url);
    let ctx = Ctx::new(site).with("mcp", mcp.to_string());
    let info = &site.info;
    let mut software = json!({
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        "name": info.product.name,
        "description": info.product.description,
        "url": format!("{pages}/"),
        "publisher": { "@type": "Organization", "name": info.operator.name },
    });
    if let Some(category) = &info.software.category {
        software["applicationCategory"] = category.clone().into();
    }
    if !info.software.operating_systems.is_empty() {
        software["operatingSystem"] = info.software.operating_systems.join(", ").into();
    }
    if let Some(offer) = &info.software.offer {
        software["offers"] = json!({
            "@type": "Offer",
            "price": offer.price,
            "priceCurrency": offer.currency,
        });
    }
    if let Some(preview) = site.named(info.assets.preview.as_ref()) {
        software["image"] = format!("{hub}{}", preview.url()).into();
    }
    if site.pages.contains_key("docs") {
        software["softwareHelp"] =
            json!({ "@type": "CreativeWork", "url": format!("{pages}/docs") });
    }
    let mut out = vec![software];
    if front == Front::Unclaimed {
        return out;
    }
    let shown: Vec<&str> = info.sections().collect();
    let landing = &site.landing;
    if shown.contains(&"how") && !landing.how.steps.is_empty() {
        let steps: Vec<Value> = landing
            .how
            .steps
            .iter()
            .enumerate()
            .map(|(i, step)| {
                json!({
                    "@type": "HowToStep",
                    "position": i + 1,
                    "name": words(&ctx, &step.title),
                    "text": step.text.pick(front.key()).map(|t| words(&ctx, t)).unwrap_or_default(),
                    "url": format!("{pages}/#how"),
                })
            })
            .collect();
        out.push(json!({
            "@context": "https://schema.org",
            "@type": "HowTo",
            "name": words(&ctx, &landing.how.title),
            "step": steps,
        }));
    }
    if shown.contains(&"faq") && !landing.faq.questions.is_empty() {
        let questions: Vec<Value> = landing
            .faq
            .questions
            .iter()
            .map(|q| {
                json!({
                    "@type": "Question",
                    "name": words(&ctx, &q.q),
                    "acceptedAnswer": {
                        "@type": "Answer",
                        "text": q.a.pick(front.key()).map(|a| words(&ctx, a)).unwrap_or_default(),
                    },
                })
            })
            .collect();
        out.push(json!({
            "@context": "https://schema.org",
            "@type": "FAQPage",
            "mainEntity": questions,
        }));
    }
    // The site's own name and who runs it, as search engines name a site and show its logo.
    out.push(json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": info.product.name,
        "url": format!("{pages}/"),
    }));
    let mut organization = json!({
        "@context": "https://schema.org",
        "@type": "Organization",
        "name": info.operator.name,
        "url": format!("{pages}/"),
    });
    if let Some(logo) = site.named(info.assets.logo.as_ref().or(info.assets.icon.as_ref())) {
        organization["logo"] = format!("{hub}{}", logo.url()).into();
    }
    out.push(organization);
    out
}

/// Copy as plain words: placeholders filled, and `**`, `*`, `` ` `` and `[label](href)`
/// dropped to their text.
pub fn words(ctx: &Ctx, text: &str) -> String {
    let plain = ctx.plain(text);
    let mut out = String::with_capacity(plain.len());
    let mut rest = plain.as_str();
    while let Some(c) = rest.chars().next() {
        if c == '['
            && let Some(close) = rest.find("](")
            && let Some(end) = rest[close..].find(')')
        {
            out.push_str(&rest[1..close]);
            rest = &rest[close + end + 1..];
            continue;
        }
        if !matches!(c, '*' | '`') {
            out.push(c);
        }
        rest = &rest[c.len_utf8()..];
    }
    out
}
