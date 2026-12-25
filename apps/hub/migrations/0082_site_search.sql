-- Cloud Admin › Site (POA&M 71, slice 1: Pages and Search): what the service's staff set for the
-- public site's search presence, kept over the site directory's own words (the site domain's
-- `site::manage`). Each public page's search title (at most 60 characters), its description (at
-- most 160), its share picture (one of the site's own pictures, by its name) and whether search
-- engines may index it; and the search engines' site verification codes, which the landing page
-- carries as their meta tags. A page with no row says what the site's files say; a row's empty
-- field is the site's own word too, so "use the site's words" is the row gone. Every change is a
-- step on the hub's audit chain (its home tenant's), in the same transaction.
--
-- Hub-wide, like content_items: the site is the operator's, read for every public page before
-- anyone is known, and no tenant's data is here, so there is no tenant column and no row-level
-- security. Who may read it and change it (content:read, content:manage) the hub checks before it
-- writes. Add-only.
CREATE TABLE devagotchi.site_pages (
  page TEXT PRIMARY KEY CHECK (page IN ('landing', 'docs', 'about', 'expert', 'support', 'privacy',
    'terms', 'blog', 'guides', 'help', 'videos', 'changelog')),
  title TEXT CHECK (title IS NULL OR length(title) BETWEEN 1 AND 60),
  description TEXT CHECK (description IS NULL OR length(description) BETWEEN 1 AND 160),
  image TEXT CHECK (image IS NULL OR length(image) BETWEEN 1 AND 200),
  -- false: the page carries `noindex` and is left out of the sitemap.
  indexed BOOLEAN NOT NULL DEFAULT true,
  changed_by TEXT NOT NULL,
  changed_at BIGINT NOT NULL
);

-- The short token each search engine gives a site to prove it is its owner's (Google Search
-- Console's `google-site-verification`, Bing Webmaster Tools' `msvalidate.01`): never markup.
CREATE TABLE devagotchi.site_verifications (
  engine TEXT PRIMARY KEY CHECK (engine IN ('google', 'bing')),
  code TEXT NOT NULL CHECK (code ~ '^[A-Za-z0-9_-]{1,100}$'),
  changed_by TEXT NOT NULL,
  changed_at BIGINT NOT NULL
);

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.site_pages TO devagotchi_hub;
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.site_verifications TO devagotchi_hub;
  END IF;
END $$;
