// What `content_list` and `content_preview` answer, shaped exactly as the generated types, for the
// stories and tests of Cloud Admin › Content: a site with a post of its own files, a draft written
// here, release notes scheduled, a how-to changed here with its video, a help article and a video;
// the same as staff without content:manage see it; a hub that keeps nothing; and an empty site.
// The field groups are the hub's (`content::schema::model::TYPES`).

import type { ContentAnswer, ContentField, ContentPreview, ContentRow, ContentType, Item } from "../../../../../api/generated/content.ts";

/** The hub's clock in every fixture: 2026-12-21 15:00 UTC. */
export const NOW = 1_797_865_200;

const f = (name: string, input: ContentField["input"], required: boolean, max: number): ContentField => ({ name, input, required, max });
const common = [f("slug", "text", true, 80), f("title", "text", true, 120), f("description", "long_text", true, 300), f("author", "text", true, 80), f("tags", "tags", false, 8), f("share_image", "picture", false, 0)];
const body = f("body", "markdown", true, 100_000);
const bodyOptional = f("body", "markdown", false, 100_000);

export const types: ContentType[] = [
  { kind: "post", section: "blog", fields: [...common, body] },
  { kind: "guide", section: "guides", fields: [...common, body, f("category", "text", false, 40), f("order", "number", false, 1000)] },
  {
    kind: "how_to",
    section: "guides",
    fields: [...common, f("steps", "steps", true, 30), bodyOptional, f("category", "text", false, 40), f("order", "number", false, 1000), f("minutes", "number", false, 600), f("video", "video", false, 0)],
  },
  { kind: "video", section: "videos", fields: [...common, f("video", "video", true, 0), bodyOptional] },
  { kind: "changelog", section: "changelog", fields: [...common, f("release", "text", true, 40), body] },
  { kind: "support", section: "help", fields: [...common, f("category", "text", true, 40), body] },
];

const item = (more: Partial<Item> & Pick<Item, "kind" | "slug" | "title">): Item => ({
  description: "",
  author: "Ada",
  tags: [],
  body: "",
  share_image: null,
  category: null,
  order: null,
  release: null,
  steps: [],
  minutes: null,
  video: null,
  ...more,
});

const SITE = "https://example.com";
const row = (it: Item, more: Partial<ContentRow>): ContentRow => ({
  item: it,
  section: types.find((type) => type.kind === it.kind)!.section,
  status: "published",
  publish_at: NOW - 86_400 * 3,
  updated_at: NOW - 86_400 * 3,
  updated_by: null,
  origin: "site",
  removed: false,
  live: true,
  url: `${SITE}/${types.find((type) => type.kind === it.kind)!.section}/${it.slug}`,
  ...more,
});

export const welcome = row(
  item({ kind: "post", slug: "welcome", title: "Welcome to the blog", description: "What this blog is for.", tags: ["news"], body: "This is where we say what is new.", share_image: "preview.png" }),
  {},
);
export const draft = row(item({ kind: "post", slug: "winter-plans", title: "What comes this winter", description: "The next three months.", body: "## Soon\n\nMore." }), {
  status: "draft",
  publish_at: null,
  updated_at: NOW - 3_600,
  updated_by: "acct-ada",
  origin: "hub",
  live: false,
});
export const scheduled = row(item({ kind: "changelog", slug: "v1-2-0", title: "Version 1.2.0", description: "What changed.", release: "1.2.0", body: "- Faster." }), {
  status: "scheduled",
  publish_at: NOW + 86_400,
  updated_at: NOW - 7_200,
  updated_by: "acct-ada",
  origin: "hub",
  live: false,
});
export const howTo = row(
  item({
    kind: "how_to",
    slug: "connect-claude",
    title: "Connect Claude",
    description: "Four steps, about two minutes.",
    category: "Getting started",
    minutes: 2,
    tags: ["claude", "setup"],
    video: { youtube: "dQw4w9WgXcQ", file: null, seconds: 90, rendered: true },
    steps: [
      { title: "Open Claude's connectors", text: "Customize, Connectors, Add.", image: "preview.png", start: 0, end: 20 },
      { title: "Give its address", text: "Use the MCP address.", image: null, start: null, end: null },
    ],
  }),
  { origin: "edited", updated_by: "acct-ada", updated_at: NOW - 600 },
);
export const help = row(item({ kind: "support", slug: "add-a-machine", title: "How do I add a machine?", description: "One line on the machine.", category: "Getting started", body: "Ask your AI." }), {});
export const tour = row(item({ kind: "video", slug: "tour", title: "The tour", description: "Two minutes around it.", video: { youtube: "aqz-KE-bpKQ", file: null, seconds: 120, rendered: false } }), {});

export const full: ContentAnswer = {
  types,
  items: [howTo, draft, scheduled, welcome, help, tour],
  pictures: ["diagram.svg", "preview.png"],
  videos: ["tour.mp4"],
  site: SITE,
  stored: true,
  can_change: true,
  server_now: NOW,
};

/** Staff without content:manage: everything shown, nothing to change. */
export const staffSees: ContentAnswer = { ...full, can_change: false };

/** A hub with no accounts of its own: the site's files, as they are. */
export const filesOnly: ContentAnswer = { ...full, items: [welcome, help], stored: false };

export const empty: ContentAnswer = { ...full, items: [] };

export const previewOk: ContentPreview = {
  problems: [],
  html: '<article class="entry"><header class="content-head"><h1>What comes this winter</h1><p class="lede">The next three months.</p></header><div class="prose"><h2 id="soon">Soon</h2><p>More.</p></div></article>',
  url: `${SITE}/blog/winter-plans`,
};

export const previewProblems: ContentPreview = {
  problems: [
    { field: "title", message: "Write the title." },
    { field: "body", message: "a ``` code block is not closed: end it with a line of ```" },
  ],
  html: '<article class="entry"><div class="prose"><pre tabindex="0"><code>never closed</code></pre></div></article>',
  url: `${SITE}/blog/winter-plans`,
};
