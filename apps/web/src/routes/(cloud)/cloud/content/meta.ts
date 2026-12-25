// Cloud Admin, Content: the site's blog posts and release notes, its guides and how-tos, its help
// articles and its videos (`content_list` and its changes, apps/hub/src/site/content). Each tab is one
// page folder, `[tab]`, drawn for that tab's kinds; `content:read` sees, `content:manage` changes.
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Content",
  order: 40,
  icon: "newspaper",
  access: "content:read",
  pages: {
    posts: { label: "Posts", order: 1 },
    guides: { label: "Guides", order: 2 },
    help: { label: "Help", order: 3 },
    videos: { label: "Videos", order: 4 },
  },
} satisfies SectionMeta;
