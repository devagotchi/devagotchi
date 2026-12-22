<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { ApiError } from "../../../../../api/call.ts";
  import ContentView from "./ContentView.svelte";
  import { draft, empty, filesOnly, full, howTo, previewOk, previewProblems, staffSees, welcome } from "./fixtures.ts";
  import { blank } from "./state.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/Content",
    component: ContentView,
  });

  const tabs = (current: string): PageNav => ({
    section: "Content",
    label: "Content pages",
    tabs: [
      { id: "posts", label: "Posts", href: "#posts", current: current === "posts" },
      { id: "guides", label: "Guides", href: "#guides", current: current === "guides" },
      { id: "help", label: "Help", href: "#help", current: current === "help" },
      { id: "videos", label: "Videos", href: "#videos", current: current === "videos" },
    ],
  });

  const refused = new ApiError("issuer_unavailable", "The hub could not reach its store just now. Nothing was changed; try again in a minute.", "/cloud/content/posts", 503);
  const invalid = new ApiError("invalid_item", "Fix these first; nothing was saved. title: Write the title.", "/cloud/content/posts", 400);
</script>

<Story name="Loading" asChild>
  <ContentView tab="posts" view={{ kind: "loading" }} nav={tabs("posts")} />
</Story>

<Story name="Refused" asChild>
  <ContentView tab="posts" view={{ kind: "refused", error: refused }} nav={tabs("posts")} />
</Story>

<Story name="Posts" asChild>
  <ContentView tab="posts" view={{ kind: "shown", answer: full }} nav={tabs("posts")} />
</Story>

<Story name="Guides" asChild>
  <ContentView tab="guides" view={{ kind: "shown", answer: full }} nav={tabs("guides")} />
</Story>

<Story name="Help" asChild>
  <ContentView tab="help" view={{ kind: "shown", answer: full }} nav={tabs("help")} />
</Story>

<Story name="Videos" asChild>
  <ContentView tab="videos" view={{ kind: "shown", answer: full }} nav={tabs("videos")} />
</Story>

<Story name="Empty" asChild>
  <ContentView tab="posts" view={{ kind: "shown", answer: empty }} nav={tabs("posts")} />
</Story>

<Story name="Staff who may only see" asChild>
  <ContentView tab="posts" view={{ kind: "shown", answer: staffSees }} nav={tabs("posts")} />
</Story>

<Story name="A hub that keeps nothing" asChild>
  <ContentView tab="posts" view={{ kind: "shown", answer: filesOnly }} nav={tabs("posts")} />
</Story>

<Story name="A new post" asChild>
  <ContentView tab="posts" view={{ kind: "shown", answer: full, open: { item: blank("post"), was: null } }} nav={tabs("posts")} />
</Story>

<Story name="A draft with its preview" asChild>
  <ContentView tab="posts" view={{ kind: "shown", answer: full, open: { item: draft.item, was: { section: "blog", slug: "winter-plans" } }, preview: previewOk }} nav={tabs("posts")} />
</Story>

<Story name="A draft with problems" asChild>
  <ContentView
    tab="posts"
    view={{ kind: "shown", answer: full, open: { item: { ...draft.item, title: "" }, was: { section: "blog", slug: "winter-plans" } }, preview: previewProblems, error: { change: "save", error: invalid } }}
    nav={tabs("posts")}
  />
</Story>

<Story name="A how to with its steps and video" asChild>
  <ContentView tab="guides" view={{ kind: "shown", answer: full, open: { item: howTo.item, was: { section: "guides", slug: "connect-claude" } } }} nav={tabs("guides")} />
</Story>

<Story name="Saving" asChild>
  <ContentView tab="posts" view={{ kind: "shown", answer: full, open: { item: welcome.item, was: { section: "blog", slug: "welcome" } }, busy: "save" }} nav={tabs("posts")} />
</Story>

<Story name="Saved" asChild>
  <ContentView tab="posts" view={{ kind: "shown", answer: full, done: { change: "publish", recorded: "Published the post blog/welcome: Welcome to the blog" } }} nav={tabs("posts")} />
</Story>
