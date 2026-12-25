// What Site › Search's endpoints answer, as recorded, typed against the generated client: the site as
// it ships (no codes, every check passed), the same with both codes and a page whose structured data
// needs attention, read only, and the refusals.

import { ApiError } from "../../../../../api/call.ts";
import type { PageCheck, SitePage, SiteSearchAnswer } from "../../../../../api/generated/site.ts";

const SITE = "https://acme.example";

const PAGES: SitePage[] = ["landing", "about", "expert", "docs", "support", "privacy", "terms", "blog", "guides", "help", "videos", "changelog"];

/** The landing page's blocks, as the hub writes them. */
const landing: PageCheck = {
  page: "landing",
  url: `${SITE}/`,
  found: [
    { kind: "SoftwareApplication", missing: [], recommended: ["aggregateRating or review"] },
    { kind: "HowTo", missing: [], recommended: ["totalTime"] },
    { kind: "FAQPage", missing: [], recommended: [] },
    { kind: "WebSite", missing: [], recommended: [] },
    { kind: "Organization", missing: [], recommended: [] },
  ],
  absent: [],
  unreadable: [],
  passed: true,
};

const plain = (page: SitePage): PageCheck => ({ page, url: `${SITE}/${page}`, found: [], absent: [], unreadable: [], passed: true });

const robots = `# Acme Relay: ${SITE}
# ${SITE}/llms.txt

User-agent: *
Allow: /
Disallow: /home
Disallow: /cloud
Disallow: /account
Disallow: /api
Disallow: /mcp

Sitemap: ${SITE}/sitemap.xml
`;

/** As it ships: no codes, every page's structured data whole. */
const ships: SiteSearchAnswer = {
  sitemap: [
    { loc: `${SITE}/`, lastmod: null },
    { loc: `${SITE}/docs`, lastmod: "2026-12-20" },
    { loc: `${SITE}/about`, lastmod: "2026-12-24" },
    { loc: `${SITE}/privacy`, lastmod: "2026-12-01" },
    { loc: `${SITE}/terms`, lastmod: "2026-12-01" },
    { loc: `${SITE}/connect`, lastmod: null },
    { loc: `${SITE}/blog`, lastmod: "2026-12-22" },
    { loc: `${SITE}/blog/welcome-to-acme-relay-and-what-it-does-for-your-servers`, lastmod: "2026-12-22" },
  ],
  sitemap_url: `${SITE}/sitemap.xml`,
  robots,
  robots_url: `${SITE}/robots.txt`,
  verification: { google: null, bing: null },
  checks: PAGES.map((page) => (page === "landing" ? landing : plain(page))),
  site: SITE,
  can_change: true,
};

/** Both codes kept; the landing page without its organisation, and a block that does not read. */
const attention: SiteSearchAnswer = {
  ...ships,
  verification: { google: "a1B2c3D4e5F6g7H8i9J0_k-LmNoPqRsTuVwXyZ01234", bing: "0123456789ABCDEF0123456789ABCDEF" },
  checks: PAGES.map((page) => {
    if (page === "landing") {
      return {
        ...landing,
        found: [{ kind: "SoftwareApplication", missing: ["offers"], recommended: ["aggregateRating or review"] }, { kind: "WebSite", missing: [], recommended: [] }],
        absent: ["Organization"],
        unreadable: ["Block 3 is not JSON: expected value at line 1 column 2."],
        passed: false,
      };
    }
    return plain(page);
  }),
};

export const fixtures = {
  ships,
  attention,
  readOnly: { ...attention, can_change: false } satisfies SiteSearchAnswer,
  saved: "Changed the search engines' verification: the Google Search Console code set, the Bing Webmaster Tools code set",
  invalid: new ApiError("invalid_code", "That is not a Bing Webmaster Tools code: paste only the code, 32 letters and digits (0 to 9 and A to F), as Bing Webmaster Tools shows it. Nothing was changed.", "/cloud/site/search", 400),
  notFound: new ApiError("not_found", "Nothing here.", "/", 404),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store just now. Nothing was changed; try again in a minute.", "/cloud/site/search", 503),
};
