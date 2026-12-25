<!-- PageEditor: one public page's words for search: its search title and description, each with its count against its limit and the site's own words under it, its share picture (one of the site's), and whether search engines may find it; previews of the search result and the share card as they will show, while it is typed; Review and save (the changes shown in the app's confirm step), and Use the site's words. Draws only: the page sends each change. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { ApiError } from "../../../../../api/call.ts";
  import type { SitePage, SitePageRow, SitePagesAnswer } from "../../../../../api/generated/site.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Checkbox from "#coldlight/primitives/Checkbox/Checkbox.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import LinkPreview from "#coldlight/patterns/LinkPreview/LinkPreview.svelte";
  import { content as t } from "./content.ts";
  import { changesOf, draftOf, over, pageName, pictureUrl, shownWith, type Change, type Draft } from "./state.ts";

  interface Props {
    answer: SitePagesAnswer;
    row: SitePageRow;
    /** Starts with these words, not yet saved: for the stories. */
    start?: Draft;
    busy?: Change;
    done?: { change: Change; recorded: string };
    error?: { change: Change; error: ApiError };
    onclose?: () => void;
    onsave?: (page: SitePage, draft: Draft) => void;
    onrestore?: (page: SitePage) => void;
  }

  let { answer, row, start, busy, done, error, onclose, onsave, onrestore }: Props = $props();

  // The editor's own copy, taken once: the list opens a new editor for each page it opens.
  let draft = $state<Draft>(untrack(() => start ?? draftOf(row)));
  let confirming = $state(false);
  let pending = $state<string[]>([]);

  const mayChange = $derived(answer.can_change);
  const locked = $derived(!mayChange || busy !== undefined);
  const shown = $derived(shownWith(row, draft));
  const changes = $derived(changesOf(row, draft));
  const tooLong = $derived(over(answer, draft));
  const pictures = $derived([
    { value: "", label: row.own.image ? t.editor.sitesPicture(row.own.image) : t.editor.noPicture },
    ...answer.pictures.map((picture) => ({ value: picture.name, label: picture.name })),
  ]);

  function review(event: SubmitEvent) {
    event.preventDefault();
    if (locked || changes.length === 0 || tooLong) return;
    pending = changes;
    confirming = true;
  }

  function confirm() {
    confirming = false;
    onsave?.(row.page, $state.snapshot(draft) as Draft);
  }
</script>

<form class="editor" onsubmit={review} novalidate>
  <div class="head">
    <Button emphasis="quiet" onclick={() => onclose?.()}>{t.editor.back}</Button>
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the page on the site, which the hub serves -->
    <a href={row.url} target="_blank" rel="noopener">{t.editor.open}</a>
  </div>

  {#if done}<Notice tone="success" title={done.change === "save" ? t.editor.saved : t.editor.restored} live>{done.recorded}</Notice>{/if}
  {#if error}
    <Notice tone="danger" title={t.refusals[error.error.code]?.title ?? t.changeRefused} live>{error.error.message}</Notice>
  {/if}

  <Card title={t.editor.title(pageName(row.page))} description={row.edit && row.changed_by_name ? t.editor.changedBy(row.changed_by_name, t.time(row.edit.changed_at)) : t.editor.own} headingLevel={2}>
    <div class="fields">
      <Field
        label={t.editor.fields.title.label}
        hint={`${t.editor.fields.title.hint} ${t.editor.sitesOwn(row.own.title)}`}
        bind:value={draft.title}
        limit={answer.title_max}
        count={t.editor.count}
        error={error?.error.code === "title_too_long" ? error.error.message : undefined}
        disabled={locked}
      />
      <Field
        label={t.editor.fields.description.label}
        hint={`${t.editor.fields.description.hint} ${t.editor.sitesOwn(row.own.description)}`}
        multiline
        bind:value={draft.description}
        limit={answer.description_max}
        count={t.editor.count}
        error={error?.error.code === "description_too_long" ? error.error.message : undefined}
        disabled={locked}
      />
      <Select
        label={t.editor.fields.image.label}
        hint={t.editor.fields.image.hint}
        options={pictures}
        value={draft.image}
        onchange={(event) => (draft.image = (event.currentTarget as HTMLSelectElement).value)}
        error={error?.error.code === "unknown_picture" ? error.error.message : undefined}
        disabled={locked}
      />
      <Checkbox label={t.editor.fields.indexed.label} hint={t.editor.fields.indexed.hint} checked={draft.indexed} onchange={(checked) => (draft.indexed = checked)} disabled={locked} />
    </div>
    {#if mayChange}
      <div class="actions">
        <Button type="submit" tone="accent" emphasis="solid" disabled={locked || changes.length === 0 || tooLong} busy={busy === "save"}>{t.editor.review}</Button>
        {#if row.edit}
          <Button disabled={locked} busy={busy === "restore"} onclick={() => onrestore?.(row.page)}>{t.editor.restore}</Button>
        {/if}
        <span class="note" role="status">{tooLong ? t.editor.tooLong : changes.length === 0 ? t.editor.nothingChanged : ""}</span>
      </div>
    {/if}
  </Card>

  <Card title={t.editor.previews} headingLevel={2}>
    <div class="previews">
      <LinkPreview look="search" label={t.editor.search} site={answer.name} title={shown.title} url={row.url} description={shown.description} />
      <LinkPreview look="card" label={t.editor.card} title={shown.title} url={row.url} description={shown.description} image={pictureUrl(answer, shown.image)} />
    </div>
  </Card>
</form>

<Dialog bind:open={confirming} title={t.confirm.title} description={t.confirm.description} closeLabel={t.confirm.close}>
  <ul class="changes" aria-label={t.confirm.label}>
    {#each pending as line (line)}<li>{line}</li>{/each}
  </ul>
  {#snippet actions()}
    <Button onclick={() => (confirming = false)}>{t.confirm.cancel}</Button>
    <Button tone="accent" emphasis="solid" onclick={confirm}>{t.confirm.confirm}</Button>
  {/snippet}
</Dialog>

<style>
  .editor {
    display: grid;
    gap: var(--cl-space-s);
    min-inline-size: 0;
  }

  .head,
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
  }

  .head a {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }

  .fields,
  .previews {
    display: grid;
    gap: var(--cl-space-s);
    min-inline-size: 0;
  }

  .actions {
    margin-block-start: var(--cl-space-s);
  }

  .note {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .changes {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding-inline-start: var(--cl-space-m);
  }
</style>
