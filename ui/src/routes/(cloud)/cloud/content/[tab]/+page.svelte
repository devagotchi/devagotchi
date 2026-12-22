<!-- /cloud/content/<tab>: reads the site's content through the generated client (ContentView), and sends each change one at a time (save, publish or schedule, unpublish, delete, restore); each answers with what the audit chain recorded and everything as it now stands. The form's preview asks the hub to draw the item; a how-to's steps download as the video composition's props. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { ApiError, call } from "../../../../../api/call.ts";
  import {
    contentDelete,
    contentList,
    contentPreview,
    contentPublish,
    contentRestore,
    contentSave,
    contentUnpublish,
    contentVideoProps,
    type ContentChanged,
    type ContentRef,
    type Item,
  } from "../../../../../api/generated/content.ts";
  import { content } from "../../content.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { words as t } from "./content.ts";
  import ContentView from "./ContentView.svelte";
  import { isTab, type Change, type ContentState, type Draft, type Tab } from "./state.ts";

  const tab = $derived<Tab>(isTab(page.params.tab) ? page.params.tab : "posts");
  let view = $state<ContentState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(contentList, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  function open(draft: Draft) {
    if (view.kind === "shown") view = { kind: "shown", answer: view.answer, open: draft };
  }

  function close() {
    if (view.kind === "shown") view = { kind: "shown", answer: view.answer };
  }

  /** Sends one change; `after` is the item open afterwards (none: back to the list). */
  async function change(what: Change, run: () => Promise<ContentChanged>, after: (answer: ContentChanged) => Draft | undefined) {
    if (view.kind !== "shown" || view.busy) return;
    const shown = view;
    view = { ...shown, busy: what, done: undefined, error: undefined };
    try {
      const changed = await run();
      view = { kind: "shown", answer: changed.answer, open: after(changed), done: { change: what, recorded: changed.recorded } };
    } catch (error) {
      view = { ...shown, busy: undefined, error: { change: what, error: asApiError(error) } };
    }
  }

  /** The saved item, open again at its own address. */
  const reopened = (item: Item) => (): Draft => ({ item, was: { section: sectionOf(item), slug: item.slug } });
  const sectionOf = (item: Item) => (view.kind === "shown" ? (view.answer.types.find((type) => type.kind === item.kind)?.section ?? "blog") : "blog");
  const same = (target: ContentRef) => (changed: ContentChanged): Draft | undefined => {
    const row = changed.answer.items.find((each) => each.section === target.section && each.item.slug === target.slug);
    return row ? { item: row.item, was: target } : undefined;
  };

  const save = (draft: Draft) => change("save", () => call(contentSave, { item: draft.item, was: draft.was }), reopened(draft.item));
  const publish = (target: ContentRef, at: string | null) => change(at ? "schedule" : "publish", () => call(contentPublish, { ...target, at }), same(target));
  const unpublish = (target: ContentRef) => change("unpublish", () => call(contentUnpublish, target), same(target));
  const remove = (target: ContentRef) => change("delete", () => call(contentDelete, target), () => undefined);
  const restore = (target: ContentRef) => change("restore", () => call(contentRestore, target), same(target));

  async function preview(item: Item) {
    if (view.kind !== "shown") return;
    view = { ...view, drawing: true };
    try {
      const drawn = await call(contentPreview, { item });
      if (view.kind === "shown") view = { ...view, drawing: false, preview: drawn };
    } catch (error) {
      if (view.kind === "shown") view = { ...view, drawing: false, error: { change: "save", error: asApiError(error) } };
    }
  }

  /** The how-to's steps as the video composition's props, saved as how-to.json. */
  async function video(target: ContentRef) {
    if (view.kind !== "shown" || view.busy) return;
    const shown = view;
    view = { ...shown, busy: "video", error: undefined };
    try {
      const props = await call(contentVideoProps, target);
      const file = URL.createObjectURL(new Blob([JSON.stringify(props, null, 2)], { type: "application/json" }));
      const link = document.createElement("a");
      link.href = file;
      link.download = "how-to.json";
      link.click();
      URL.revokeObjectURL(file);
      view = { ...shown, busy: undefined, done: { change: "video", recorded: t.video.downloaded } };
    } catch (error) {
      view = { ...shown, busy: undefined, error: { change: "video", error: asApiError(error) } };
    }
  }

  onMount(() => void load());
</script>

<svelte:head>
  <title>{t.tabs[tab].title} · {content.title}</title>
</svelte:head>

<ContentView
  {tab}
  {view}
  nav={nav()}
  onopen={open}
  onclose={close}
  onsave={save}
  onpreview={preview}
  onpublish={publish}
  onunpublish={unpublish}
  ondelete={remove}
  onrestore={restore}
  onvideo={video}
  onretry={load}
/>
