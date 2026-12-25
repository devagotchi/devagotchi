// Every word Cloud Admin › Site › Pages shows (ui.md U8), in plain words for someone who does not
// code. The pages, their words as the site writes them and as served, the pictures and the limits
// are the engine's (`site_pages_list`, `site_page_save`, `site_page_restore`); these are the words
// around them. `refusals` is checked against the codes those endpoints declare. No product name.

const when = new Intl.DateTimeFormat("en", { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });

export const content = {
  title: "Pages",
  summary: "How each public page of your site shows in search engines and when someone shares its link.",
  how: "How these words work",
  help: [
    "A search engine shows a page as its title, its address and its description; a chat or a social post shows its share picture over the same words. Each page starts with the words of your site's own files.",
    "Change a page's words here and they are on the live site at once: in its title, in its description and on its share card. The words on the page itself stay as they are. Use the site's words to go back to its own.",
    "A page set not to be found is marked for search engines to leave out (noindex) and taken off the sitemap; anyone with its address still opens it.",
    "Reading this page needs content:read; changing it needs content:manage, and every change is on the audit chain with who made it.",
  ],
  loading: "Reading the site's pages…",
  refusedTitle: "The site's pages could not be read",
  changeRefused: "Nothing was changed",
  retry: "Try again",
  viewOnly: {
    title: "You can read these",
    body: "Changing them needs a role with content:manage.",
  },
  /** Each page by its name. */
  pages: {
    landing: "Home page",
    about: "About",
    expert: "Talk to an expert",
    docs: "Docs",
    support: "Support",
    privacy: "Privacy policy",
    terms: "Terms",
    blog: "Blog",
    guides: "Guides",
    help: "Help",
    videos: "Videos",
    changelog: "Changelog",
  } as Record<string, string>,
  /** How many pages search engines may find. */
  count: (found: number, all: number) => `${found} of ${all} pages can be found`,
  table: {
    caption: "The site's pages",
    columns: { page: "Page", title: "Search title", description: "Description", found: "In search", words: "Words" },
    words: {
      search: "Search the pages",
      searchHint: "Name, title or description",
      chips: "Show only",
      clear: "Clear the search and filters",
      noMatch: "No page matches the search and filters",
      results: (shown: number, total: number) => `${shown} of ${total} pages`,
      page: (from: number, to: number, total: number) => `${from} to ${to} of ${total}`,
      pages: "Pages",
      previous: "Previous",
      next: "Next",
      loading: "Reading the site's pages…",
    },
    chips: { changed: "Changed here", hidden: "Not in search" },
    found: "Can be found",
    hidden: "Not in search",
    own: "The site's words",
    changed: "Changed here",
  },
  editor: {
    back: "Back to the pages",
    title: (page: string) => `${page}: how it shows`,
    open: "Open the page",
    changedBy: (name: string, at: string) => `Changed by ${name}, ${at}`,
    own: "It says what the site's own files say.",
    fields: {
      title: {
        label: "Search title",
        hint: "The whole title a search engine shows as the link. Leave it empty for the site's own.",
      },
      description: {
        label: "Description",
        hint: "One or two sentences a search engine shows under the title. Leave it empty for the site's own.",
      },
      image: {
        label: "Share picture",
        hint: "What a chat or a social post shows over the title when someone shares the link: one of your site's pictures.",
      },
      indexed: {
        label: "Search engines may find this page",
        hint: "Untick it to ask search engines to leave it out and to take it off the sitemap.",
      },
    },
    /** A field's count against its limit. */
    count: (length: number, limit: number) => `${length} of ${limit} characters`,
    sitesOwn: (words: string) => `The site's own: ${words}`,
    sitesPicture: (name: string) => `The site's picture (${name})`,
    noPicture: "No picture",
    previews: "How it will show",
    search: "In a search engine's results",
    card: "On a share card",
    review: "Review and save",
    restore: "Use the site's words",
    nothingChanged: "No changes yet",
    tooLong: "Shorten what is over its limit before saving.",
    saved: "Saved. The live site shows it now.",
    restored: "The site's own words are back on the live site.",
  },
  confirm: {
    title: "Save these words?",
    description: "They are on the live site the moment you save, for search engines and share cards alike.",
    label: "The changes",
    line: (field: string, before: string, after: string) => `${field}: ${before} → ${after}`,
    empty: "the site's own",
    yes: "Found by search engines",
    no: "Not found by search engines",
    cancel: "Keep editing",
    confirm: "Save",
    close: "Close",
  },
  time: (secs: number) => `${when.format(new Date(secs * 1000))} UTC`,
  refusals: {
    not_found: { title: "Only the people who run this hub see this page" },
    not_from_this_hub: { title: "Change it from this service's own page" },
    not_permitted: { title: "Your role cannot change these" },
    invalid_request: { title: "That was not understood" },
    title_too_long: { title: "The search title is too long" },
    description_too_long: { title: "The description is too long" },
    unknown_picture: { title: "That is not one of the site's pictures" },
    nothing_to_restore: { title: "It already says the site's words" },
    not_stored: { title: "This hub keeps no changes" },
    issuer_unavailable: { title: "The hub could not reach its store" },
  } as Record<string, { title: string }>,
};
