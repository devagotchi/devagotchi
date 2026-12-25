-- The site's content (the content domain; POA&M 99): its posts, guides, how-tos, videos,
-- changelog entries and help articles as written and published from Cloud Admin. The site's own
-- files ship the first ones; a row here is the hub's copy of an item, over the site's file of the
-- same section and slug when there is one, and a removed row hides that file's item. Hub-wide,
-- not a tenant's: the site is the operator's, and no tenant column or row-level security applies.
-- The item's fields are JSON text the hub checks against its content model before it writes; its
-- state and times are columns so the served set is one query. Every change is on the hub's
-- audit chain. Add-only.
CREATE TABLE devagotchi.content_items (
  section TEXT NOT NULL CHECK (section IN ('blog', 'guides', 'videos', 'changelog', 'help')),
  slug TEXT NOT NULL CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$' AND length(slug) <= 80),
  kind TEXT NOT NULL CHECK (kind IN ('post', 'guide', 'how_to', 'video', 'changelog', 'support')),
  fields TEXT NOT NULL CHECK (length(fields) <= 400000),
  status TEXT NOT NULL CHECK (status IN ('draft', 'scheduled', 'published')),
  publish_at BIGINT,
  -- 1: the site's file of this section and slug is not served (it was deleted here).
  removed INTEGER NOT NULL DEFAULT 0 CHECK (removed IN (0, 1)),
  created_by TEXT NOT NULL,
  created_at BIGINT NOT NULL,
  updated_by TEXT NOT NULL,
  updated_at BIGINT NOT NULL,
  PRIMARY KEY (section, slug),
  CHECK (status <> 'scheduled' OR publish_at IS NOT NULL)
);
CREATE INDEX content_items_served ON devagotchi.content_items (status, publish_at);

-- Who may read and change it: content:read and content:manage, held by Admin (every permission)
-- and content:read by Read-only, as the hub's code syncs the built-in roles at every start.
INSERT INTO devagotchi.authz_role_permissions (role_id, permission) VALUES
  ('admin', 'content:read'),
  ('admin', 'content:manage'),
  ('read-only', 'content:read')
  ON CONFLICT DO NOTHING;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.content_items TO devagotchi_hub;
  END IF;
END $$;
