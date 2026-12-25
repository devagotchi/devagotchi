import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "LinkPreview",
  level: "pattern",
  summary:
    "A page as others show its link before anyone opens it: as a search engine lists it in its results (its address, its title as the link, its description), or as a share card in a chat or a social post (its picture, its site, its title and description).",
  use: "Beside the fields that set a page's search title, description and share picture, so a person sees what they are writing as the world will see it, while they type. Give it the words as the hub will serve them.",
  avoid: "A link a person follows: use a link. A summary of a page inside the app: use a Card.",
  variants: {
    look: {
      description: "Where the link is shown.",
      default: "search",
      values: {
        search: "A search engine's result: the address over the title, the title as a link that stops at one line, the description under it.",
        card: "A share card: the picture across the top (or a plain band when there is none), then the site's address, the title and the description.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What the preview is, as its accessible name (How a search engine shows it)." },
    { name: "title", type: "string", required: true, description: "The page's title as it will be served." },
    { name: "url", type: "string", required: true, description: "The page's address." },
    { name: "description", type: "string", required: true, description: "The page's description as it will be served." },
    { name: "look", type: "'search' | 'card'", description: "See the look variants." },
    { name: "site", type: "string", description: "The site's name, shown on a search result over its address." },
    { name: "image", type: "string", description: "On a card, the address of its picture. Without it the card shows a plain band." },
  ],
  a11y: "A figure named by its label: what it shows is read as plain text, its title never a link that goes anywhere, so it adds no stop to the keyboard's way through the page. Its picture is decorative (empty alt): the title says what the page is.",
  example:
    '<LinkPreview look="search" label="How a search engine shows it" title="About · Acme" url="https://acme.example/about" description="Who we are." site="Acme" />',
} as const satisfies ComponentMeta;

export type LinkPreviewLook = keyof typeof meta.variants.look.values;

/** An address as a search engine writes it over its result: the host, then each part of the path. */
export function crumbs(url: string): string {
  try {
    const parsed = new URL(url);
    const parts = parsed.pathname.split("/").filter((part) => part !== "");
    return [parsed.host, ...parts].join(" › ");
  } catch {
    return url;
  }
}

/** An address's host, as a share card shows it. */
export function hostOf(url: string): string {
  try {
    return new URL(url).host;
  } catch {
    return url;
  }
}
