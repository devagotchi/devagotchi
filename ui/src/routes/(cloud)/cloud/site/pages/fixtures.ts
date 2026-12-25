// What Site › Pages' endpoints answer, as recorded, typed against the generated client: every page
// with the site's own words, two pages changed here (one kept out of search), the same read only,
// and the refusals.

import { ApiError } from "../../../../../api/call.ts";
import type { PageEdit, SitePage, SitePageRow, SitePagesAnswer } from "../../../../../api/generated/site.ts";

const SITE = "https://acme.example";
const NAME = "Acme Relay";
const PREVIEW = "preview.png";

/** The site's own words of each page, as its files write them. */
const OWN: Record<SitePage, [string, string]> = {
  landing: [`Run your AI on your own servers · ${NAME}`, "Connect your AI apps to your own servers through one address, with a shared board and approvals on your phone."],
  about: [`About ${NAME} · ${NAME}`, `Who ${NAME} is for, what it does today, and who runs it.`],
  expert: [`Talk to an expert · ${NAME}`, "Tell us what you are building and a person writes back."],
  docs: [`Docs · ${NAME}`, `What ${NAME} is and how to connect an AI app to it.`],
  support: [`Support · ${NAME}`, "Where to get help, and how fast."],
  privacy: [`Privacy policy · ${NAME}`, "What the service keeps about you, why, and for how long."],
  terms: [`Terms · ${NAME}`, "The terms of the service."],
  blog: [`Blog · ${NAME}`, "News and notes from the team."],
  guides: [`Guides · ${NAME}`, "Step-by-step guides and how-tos."],
  help: [`Help · ${NAME}`, "Answers to what people ask."],
  videos: [`Videos · ${NAME}`, "Short videos of the product at work."],
  changelog: [`Changelog · ${NAME}`, "What changed in each release."],
};

const ORDER: SitePage[] = ["landing", "about", "expert", "docs", "support", "privacy", "terms", "blog", "guides", "help", "videos", "changelog"];

function row(page: SitePage, edit: PageEdit | null = null): SitePageRow {
  const [title, description] = OWN[page];
  const own = { title, description, image: PREVIEW };
  return {
    page,
    url: page === "landing" ? `${SITE}/` : `${SITE}/${page}`,
    own,
    served: {
      title: edit?.title ?? title,
      description: edit?.description ?? description,
      image: edit?.image ?? PREVIEW,
    },
    indexed: edit?.indexed ?? true,
    edit,
    changed_by_name: edit ? "Grace Hopper" : null,
  };
}

const pictures = [
  { name: "diagram.svg", url: "/assets/diagram.svg?v=1" },
  { name: "icon-512.png", url: "/assets/icon-512.png?v=1" },
  { name: "preview.png", url: "/assets/preview.png?v=1" },
];

/** Nothing changed: every page says what the site's files say. */
const own: SitePagesAnswer = {
  pages: ORDER.map((page) => row(page)),
  pictures,
  name: NAME,
  site: SITE,
  title_max: 60,
  description_max: 160,
  can_change: true,
};

/** The home page with words of its own and another picture; the terms kept out of search. */
const changed: SitePagesAnswer = {
  ...own,
  pages: ORDER.map((page) => {
    if (page === "landing") {
      return row(page, {
        page,
        title: "Your AI, your servers: one address for every AI app",
        description: "Connect Claude, ChatGPT and Codex to the machines you already have, and approve what matters from your phone.",
        image: "icon-512.png",
        indexed: true,
        changed_by: "acct_grace",
        changed_at: 1766656800,
      });
    }
    if (page === "terms") {
      return row(page, { page, title: null, description: null, image: null, indexed: false, changed_by: "acct_grace", changed_at: 1766570400 });
    }
    return row(page);
  }),
};

export const fixtures = {
  own,
  changed,
  readOnly: { ...changed, can_change: false } satisfies SitePagesAnswer,
  saved: "Saved the search words of /: title \"Your AI, your servers: one address for every AI app\", picture icon-512.png, indexed",
  tooLong: new ApiError("title_too_long", "The search title is 61 characters; it holds at most 60, so a search engine shows it whole. Nothing was changed.", "/cloud/site/pages", 400),
  notPermitted: new ApiError("not_permitted", "Your role does not include content:manage. Nothing was changed.", "/cloud", 403),
  notFound: new ApiError("not_found", "Nothing here.", "/", 404),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store just now. Nothing was changed; try again in a minute.", "/cloud/site/pages", 503),
};
