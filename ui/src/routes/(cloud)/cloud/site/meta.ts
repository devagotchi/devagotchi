// Cloud Admin, Site: the public site's search presence, for an operator who does not code
// (POA&M 71, slice 1; engine/hub/src/site/manage). Pages: each public page's search title,
// description, share picture and whether search engines index it (`site_pages_list`,
// `site_page_save`, `site_page_restore`). Search: the sitemap's pages, the robots rules, the search
// engines' verification codes and each page's structured data (`site_search_get`,
// `site_verification_set`). `content:read` sees, `content:manage` changes: the people who edit the
// site's words.
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Site",
  order: 42,
  icon: "globe",
  access: "content:read",
  pages: {
    pages: { label: "Pages", order: 1 },
    search: { label: "Search", order: 2 },
  },
} satisfies SectionMeta;
