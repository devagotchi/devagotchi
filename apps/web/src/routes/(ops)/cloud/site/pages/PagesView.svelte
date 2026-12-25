<!-- PagesView: Cloud Admin › Site › Pages (site_pages_list): every public page with its search title, its description and whether search engines may find it, with how many can; a page opened in its editor (PageEditor) with its counters, its previews, Review and save, and Use the site's words. Staff without content:manage see everything and change nothing. Draws only: the page reads and writes. -->
<script lang="ts">
  import type { SitePage, SitePageRow } from "../../../../../api/generated/site.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import DataTable from "#coldlight/primitives/DataTable/DataTable.svelte";
  import type { DataChip, DataColumn } from "#coldlight/primitives/DataTable/DataTable.variants.ts";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import PageEditor from "./PageEditor.svelte";
  import { pageName, rowOf, type Draft, type PagesState } from "./state.ts";

  interface Props {
    view: PagesState;
    nav?: PageNav;
    /** Starts the open page's editor with these words, not yet saved: for the stories. */
    start?: Draft;
    onopen?: (page: SitePage) => void;
    onclose?: () => void;
    onsave?: (page: SitePage, draft: Draft) => void;
    onrestore?: (page: SitePage) => void;
    onretry?: () => void;
  }

  let { view, nav, start, onopen, onclose, onsave, onrestore, onretry }: Props = $props();

  const answer = $derived(view.kind === "shown" ? view.answer : undefined);
  const open = $derived(view.kind === "shown" && answer ? rowOf(answer, view.open) : undefined);
  const found = $derived(answer?.pages.filter((row) => row.indexed).length ?? 0);

  const columns: DataColumn<SitePageRow>[] = $derived([
    { key: "page", label: t.table.columns.page, value: (row) => pageName(row.page), primary: true },
    { key: "title", label: t.table.columns.title, value: (row) => row.served.title, card: "field" },
    { key: "description", label: t.table.columns.description, value: (row) => row.served.description, card: "field", sort: false },
    { key: "found", label: t.table.columns.found, value: (row) => (row.indexed ? t.table.found : t.table.hidden), render: foundCell, search: false },
    { key: "words", label: t.table.columns.words, value: (row) => (row.edit ? t.table.changed : t.table.own), render: wordsCell, search: false },
  ]);

  const chips: DataChip<SitePageRow>[] = [
    { key: "changed", label: t.table.chips.changed, test: (row) => row.edit !== null },
    { key: "hidden", label: t.table.chips.hidden, test: (row) => !row.indexed },
  ];
</script>

{#snippet foundCell(row: SitePageRow)}
  <Badge tone={row.indexed ? "success" : "pending"}>{row.indexed ? t.table.found : t.table.hidden}</Badge>
{/snippet}

{#snippet wordsCell(row: SitePageRow)}
  <Badge tone={row.edit ? "accent" : "neutral"}>{row.edit ? t.table.changed : t.table.own}</Badge>
{/snippet}

{#snippet help()}
  {#each t.help as line (line)}<p class="help">{line}</p>{/each}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} helpLabel={t.how} {help}>
  {#snippet status()}
    {#if answer}<Badge tone={found === answer.pages.length ? "success" : "pending"}>{t.count(found, answer.pages.length)}</Badge>{/if}
  {/snippet}

  {#if view.kind === "loading"}
    <DataTable caption={t.table.caption} {columns} rows={[]} rowKey={(row) => row.page} words={t.table.words} state="loading" />
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code]?.title ?? t.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        {#if onretry}<Button onclick={() => onretry?.()}>{t.retry}</Button>{/if}
      {/snippet}
    </Notice>
  {:else if answer}
    {#if !answer.can_change}
      <Notice tone="info" title={t.viewOnly.title}>{t.viewOnly.body}</Notice>
    {/if}
    {#if open}
      {#key open.page}
        <PageEditor
          {answer}
          row={open}
          {start}
          busy={view.kind === "shown" ? view.busy : undefined}
          done={view.kind === "shown" ? view.done : undefined}
          error={view.kind === "shown" ? view.error : undefined}
          {onclose}
          {onsave}
          {onrestore}
        />
      {/key}
    {:else}
      {#if view.kind === "shown" && view.done}
        <Notice tone="success" title={view.done.change === "save" ? t.editor.saved : t.editor.restored} live>{view.done.recorded}</Notice>
      {/if}
      <DataTable caption={t.table.caption} {columns} rows={answer.pages} rowKey={(row) => row.page} words={t.table.words} {chips} pageSize={0} onopen={(row) => onopen?.(row.page)} />
    {/if}
  {/if}
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }
</style>
