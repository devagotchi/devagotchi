<!-- ItemForm: one item's form, drawn from its kind's fields as the hub declares them (the field group): the words every kind has, then the kind's own (the text in a Markdown editor with the hub's preview, a how-to's steps, a video, a release, a group). Each problem from the hub's last check is shown at its field. Its changes: check, save, publish now or at a time, unpublish, delete (confirmed), restore the site's file; for a how-to, its steps for the video composition. Draws only: the page sends each change. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { ApiError } from "../../../../../api/call.ts";
  import type { ContentAnswer, ContentPreview, ContentRef, ContentRow, Item, Kind } from "../../../../../api/generated/content.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Checkbox from "#coldlight/primitives/Checkbox/Checkbox.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import MarkdownEditor from "#coldlight/patterns/MarkdownEditor/MarkdownEditor.svelte";
  import { words as t } from "./content.ts";
  import StepsField from "./StepsField.svelte";
  import { atFrom, cleaned, filled, hasField, problemAt, slugFrom, tagsFrom, type Change, type Draft, type Filled } from "./state.ts";

  interface Props {
    answer: ContentAnswer;
    draft: Draft;
    /** The item as listed, when it exists. */
    row?: ContentRow;
    preview?: ContentPreview;
    drawing?: boolean;
    busy?: Change;
    done?: { change: Change; recorded: string };
    error?: { change: Change; error: ApiError };
    /** The kinds a new item may be, here. */
    kinds: Kind[];
    mayChange: boolean;
    onclose?: () => void;
    onsave?: (draft: Draft) => void;
    onpreview?: (item: Item) => void;
    onpublish?: (target: ContentRef, at: string | null) => void;
    onunpublish?: (target: ContentRef) => void;
    ondelete?: (target: ContentRef) => void;
    onrestore?: (target: ContentRef) => void;
    onvideo?: (target: ContentRef) => void;
  }

  let { answer, draft, row, preview, drawing = false, busy, done, error, kinds, mayChange, onclose, onsave, onpreview, onpublish, onunpublish, ondelete, onrestore, onvideo }: Props = $props();

  // The form's own copy, taken once: the parent opens a new form for each item it opens.
  let item = $state<Filled>(untrack(() => filled($state.snapshot(draft.item) as Item)));
  const was = untrack(() => draft.was);
  let tags = $state(untrack(() => (draft.item.tags ?? []).join(", ")));
  let when = $state("");
  let confirming = $state(false);
  let slugTouched = $state(was !== null);

  const has = (name: string) => hasField(answer, item.kind, name);
  const locked = $derived(!mayChange || busy !== undefined);
  const sent = (): Item => cleaned(answer, { ...($state.snapshot(item) as Filled), tags: tagsFrom(tags) });
  const pictureOptions = $derived([{ value: "", label: t.form.none }, ...answer.pictures.map((name) => ({ value: name, label: name }))]);
  const videoOptions = $derived([{ value: "", label: t.form.none }, ...answer.videos.map((name) => ({ value: name, label: name }))]);
  const kindOptions = $derived(kinds.map((kind) => ({ value: kind, label: t.kinds[kind] })));
  const problems = $derived(preview?.problems ?? []);
  const at = (field: string) => problemAt(preview, field);
  const fieldWords = (name: string) => t.form.fields[name as keyof typeof t.form.fields];
  const refusal = (change: Change) => (error?.change === change ? error.error : undefined);
  const number = (text: string): number | null => (text.trim() === "" || !Number.isFinite(Number(text)) ? null : Math.max(0, Math.floor(Number(text))));

  function titled(text: string) {
    item.title = text;
    if (!slugTouched) item.slug = slugFrom(text);
  }

  function chooseKind(kind: string) {
    const next = kind as Kind;
    item.kind = next;
    if (next === "how_to" && item.steps.length === 0) item.steps = [{ title: "", text: "", image: null, start: null, end: null }];
    if (next === "video" && !item.video) item.video = { youtube: "", file: null, seconds: null, rendered: false };
  }

  function video(): NonNullable<Item["video"]> {
    item.video ??= { youtube: "", file: null, seconds: null, rendered: false };
    return item.video;
  }

  const save = (event: SubmitEvent) => {
    event.preventDefault();
    if (!locked) onsave?.({ item: sent(), was });
  };
</script>

{#snippet refused(change: Change)}
  {@const why = refusal(change)}
  {#if why}
    <Notice tone="danger" title={t.refusals[why.code]?.title ?? t.changeRefused} live>{why.message}</Notice>
  {/if}
{/snippet}

<form class="item-form" onsubmit={save} novalidate>
  <div class="head">
    <Button emphasis="quiet" onclick={() => onclose?.()}>{t.form.back}</Button>
    {#if row}
      <Badge tone={row.removed ? "danger" : row.live ? "success" : row.status === "scheduled" ? "pending" : "neutral"}>
        {row.removed ? t.hidden : row.live ? t.live : t.status[row.status]}
      </Badge>
      {#if row.live}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the item's own page on the site, which the hub serves -->
        <a href={row.url} target="_blank" rel="noopener">{t.form.open}</a>
      {/if}
    {/if}
  </div>

  {#if done}<Notice tone="success" title={t.form.recorded} live>{done.recorded}</Notice>{/if}
  {@render refused("save")}

  <Card title={was ? t.form.editTitle(item.title || item.slug) : t.form.newTitle(t.kinds[item.kind])} headingLevel={2}>
    <div class="fields">
      {#if !was && kinds.length > 1}
        <Select label={t.form.kind} options={kindOptions} value={item.kind} onchange={(event) => chooseKind((event.currentTarget as HTMLSelectElement).value)} disabled={locked} />
      {/if}
      <Field label={t.form.fields.title.label} hint={t.form.fields.title.hint} value={item.title} oninput={(event) => titled((event.currentTarget as HTMLInputElement).value)} error={at("title")} required disabled={locked} />
      <Field label={t.form.fields.slug.label} hint={`${t.form.fields.slug.hint} ${answer.site}/…/${item.slug}`} bind:value={item.slug} oninput={() => (slugTouched = true)} error={at("slug")} required disabled={locked} />
      <Field label={t.form.fields.description.label} hint={t.form.fields.description.hint} multiline bind:value={item.description} error={at("description")} required disabled={locked} />
      <Field label={t.form.fields.author.label} hint={t.form.fields.author.hint} bind:value={item.author} error={at("author")} required disabled={locked} />
      <Field label={t.form.fields.tags.label} hint={t.form.fields.tags.hint} bind:value={tags} error={problems.find((p) => p.field.startsWith("tags"))?.message} disabled={locked} />
      <Select label={t.form.fields.share_image.label} hint={t.form.fields.share_image.hint} options={pictureOptions} value={item.share_image ?? ""} onchange={(event) => (item.share_image = (event.currentTarget as HTMLSelectElement).value || null)} error={at("share_image")} disabled={locked} />
      {#if has("category")}
        <Field label={t.form.fields.category.label} hint={t.form.fields.category.hint} value={item.category ?? ""} oninput={(event) => (item.category = (event.currentTarget as HTMLInputElement).value)} error={at("category")} disabled={locked} />
      {/if}
      {#if has("order")}
        <Field label={t.form.fields.order.label} hint={t.form.fields.order.hint} type="number" width="fit" value={item.order} oninput={(event) => (item.order = number((event.currentTarget as HTMLInputElement).value))} error={at("order")} disabled={locked} />
      {/if}
      {#if has("release")}
        <Field label={t.form.fields.release.label} hint={t.form.fields.release.hint} value={item.release ?? ""} oninput={(event) => (item.release = (event.currentTarget as HTMLInputElement).value)} error={at("release")} disabled={locked} />
      {/if}
      {#if has("minutes")}
        <Field label={t.form.fields.minutes.label} hint={t.form.fields.minutes.hint} type="number" width="fit" value={item.minutes} oninput={(event) => (item.minutes = number((event.currentTarget as HTMLInputElement).value))} error={at("minutes")} disabled={locked} />
      {/if}
      {#if has("video")}
        <fieldset class="group" disabled={locked}>
          <legend>{t.form.fields.video.label}</legend>
          <p class="hint">{t.form.fields.video.hint}</p>
          <Field label={t.form.video.youtube} value={item.video?.youtube ?? ""} oninput={(event) => (video().youtube = (event.currentTarget as HTMLInputElement).value)} error={at("video")} />
          <Select label={t.form.video.file} options={videoOptions} value={item.video?.file ?? ""} onchange={(event) => (video().file = (event.currentTarget as HTMLSelectElement).value || null)} />
          <Field label={t.form.video.seconds} type="number" width="fit" value={item.video?.seconds ?? null} oninput={(event) => (video().seconds = number((event.currentTarget as HTMLInputElement).value))} />
          <Checkbox label={t.form.video.rendered} checked={item.video?.rendered ?? false} onchange={(checked) => (video().rendered = checked)} />
        </fieldset>
      {/if}
      {#if has("steps")}
        <fieldset class="group">
          <legend>{t.form.fields.steps.label}</legend>
          <p class="hint">{t.form.fields.steps.hint}</p>
          {#if at("steps")}<p class="problem">{at("steps")}</p>{/if}
          <StepsField bind:steps={item.steps} pictures={answer.pictures} {preview} disabled={locked} />
        </fieldset>
      {/if}
      <MarkdownEditor
        label={fieldWords("body").label}
        hint={fieldWords("body").hint}
        bind:value={item.body}
        html={preview?.html}
        error={at("body")}
        words={t.form.editor}
        busy={drawing}
        onpreview={() => onpreview?.(sent())}
        height={item.kind === "guide" ? "tall" : "regular"}
      />
    </div>
    {#if preview}
      <p class="check" role="status">{problems.length > 0 ? t.form.problems(problems.length) : t.form.noProblems}</p>
    {/if}
    <div class="actions">
      <Button emphasis="outline" disabled={locked} busy={drawing} onclick={() => onpreview?.(sent())}>{t.form.check}</Button>
      <Button type="submit" tone="accent" emphasis="solid" disabled={locked} busy={busy === "save"}>{was ? t.form.save : t.form.saveNew}</Button>
    </div>
  </Card>

  {#if was && row && !row.removed && mayChange}
    <Card title={t.status[row.status]} headingLevel={2}>
      {@render refused("publish")}
      {@render refused("schedule")}
      {@render refused("unpublish")}
      <div class="actions">
        {#if !row.live}
          <Button tone="accent" emphasis="solid" disabled={locked} busy={busy === "publish"} onclick={() => onpublish?.(was, null)}>{t.form.publish}</Button>
        {/if}
        {#if row.status !== "draft"}
          <Button disabled={locked} busy={busy === "unpublish"} onclick={() => onunpublish?.(was)}>{t.form.unpublish}</Button>
        {/if}
      </div>
      <div class="schedule">
        <Field label={t.form.schedule.label} hint={t.form.schedule.hint} type="datetime-local" width="fit" bind:value={when} disabled={locked} />
        <Button disabled={locked || atFrom(when) === null} busy={busy === "schedule"} onclick={() => onpublish?.(was, atFrom(when))}>{t.form.schedule.button}</Button>
      </div>
    </Card>
  {/if}

  {#if was && item.kind === "how_to" && row}
    <Disclosure label={t.video.title} surface="edged">
      {#each t.video.help as line (line)}<p>{line}</p>{/each}
      {@render refused("video")}
      <Button busy={busy === "video"} onclick={() => onvideo?.(was)}>{t.video.download}</Button>
      <p class="hint">{t.video.command}</p>
      <Code code={t.video.commandOf(`out/${row.item.slug}.mp4`)} language="sh" />
    </Disclosure>
  {/if}

  {#if was && row && mayChange}
    <div class="actions end">
      {@render refused("restore")}
      {@render refused("delete")}
      {#if row.origin === "edited" || row.removed}
        <Button disabled={locked} busy={busy === "restore"} onclick={() => onrestore?.(was)}>{t.form.restore}</Button>
      {/if}
      {#if !row.removed}
        <Button tone="danger" disabled={locked} onclick={() => (confirming = true)}>{t.form.delete}</Button>
      {/if}
    </div>
    <Dialog bind:open={confirming} title={t.form.confirm.title(row.item.title)} closeLabel={t.form.confirm.close} tone="danger">
      <p>{row.origin === "hub" ? t.form.confirm.hub : t.form.confirm.site}</p>
      {#snippet actions()}
        <Button onclick={() => (confirming = false)}>{t.form.confirm.close}</Button>
        <Button tone="danger" emphasis="solid" busy={busy === "delete"} onclick={() => { confirming = false; ondelete?.(was); }}>{t.form.confirm.yes}</Button>
      {/snippet}
    </Dialog>
  {/if}
</form>

<style>
  .item-form {
    display: grid;
    gap: var(--cl-space-s);
    min-inline-size: 0;
  }

  .head,
  .actions,
  .schedule {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
  }

  .head a {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }

  .schedule {
    align-items: end;
    margin-block-start: var(--cl-space-s);
  }

  .actions {
    margin-block-start: var(--cl-space-s);
  }

  .end {
    justify-content: flex-end;
  }

  .fields {
    display: grid;
    gap: var(--cl-space-s);
    min-inline-size: 0;
  }

  .group {
    display: grid;
    gap: var(--cl-space-xs);
    min-inline-size: 0;
    margin: 0;
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
  }

  legend {
    padding-inline: var(--cl-space-3xs);
    font: var(--cl-type-label);
  }

  .hint,
  .check {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .problem {
    margin: 0;
    color: var(--cl-color-danger-fg);
    font: var(--cl-type-small);
  }
</style>
