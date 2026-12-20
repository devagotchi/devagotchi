<!-- MoveGuestView: moving a guest account into the person's own, in each state the screen can be in. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type {
    Clash,
    ClashAnswer,
    ClashChoice,
    MoveCounts,
    MoveGuestPreview,
    MoveGuestReceipt,
    MovingItem,
  } from "../../../api/generated/identity.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Popover from "#coldlight/primitives/Popover/Popover.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import { content } from "./content.ts";

  export type MoveGuestState =
    | { kind: "loading" }
    | { kind: "refused"; error: ApiError }
    | { kind: "preview"; preview: MoveGuestPreview; confirming?: boolean; error?: ApiError }
    | { kind: "done"; receipt: MoveGuestReceipt };

  interface Props {
    view: MoveGuestState;
    /** Moves it, with an answer for every clash. */
    onconfirm?: (choices: ClashAnswer[]) => void;
    /** Reads the preview again. */
    onretry?: () => void;
    /** Goes to a page of the hub's a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, onconfirm, onretry, onnext }: Props = $props();

  const id = $props.id();

  // The person's answers, by clash. None is chosen for them: every clash starts unanswered.
  let chosen = $state<Record<string, ClashChoice>>({});
  let renames = $state<Record<string, string>>({});

  const keyOf = (clash: Clash) => `${clash.kind}:${clash.name}`;

  function choose(clash: Clash, choice: ClashChoice) {
    const key = keyOf(clash);
    if (choice === "rename") renames[key] ??= "";
    chosen[key] = choice;
  }

  const clashes = $derived(view.kind === "preview" ? view.preview.clashes : []);
  const answered = (clash: Clash) => {
    const choice = chosen[keyOf(clash)];
    return choice !== undefined && (choice !== "rename" || (renames[keyOf(clash)] ?? "").trim() !== "");
  };
  const remaining = $derived(clashes.filter((clash) => !answered(clash)).length);

  function confirm() {
    if (remaining > 0) return;
    onconfirm?.(
      clashes.map((clash) => {
        const choice = chosen[keyOf(clash)] as ClashChoice;
        const answer: ClashAnswer = { kind: clash.kind, name: clash.name, choice };
        if (choice === "rename") answer.rename = (renames[keyOf(clash)] ?? "").trim();
        return answer;
      }),
    );
  }

  /** A `next` that is one of the hub's pages, rather than words to read. */
  const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");

  const countLines = (counts: MoveCounts) =>
    [
      { key: "machines", n: counts.machines, words: content.counts.machines(counts.machines) },
      { key: "apps", n: counts.apps, words: content.counts.apps(counts.apps) },
      { key: "boards", n: counts.boards, words: content.counts.boards(counts.boards) },
    ];
</script>

{#snippet refusal(error: ApiError, fallback: string)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? fallback} live>
    {error.message}{#if error.next && !isPage(error.next)}&nbsp;{error.next}{/if}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== content.paths.here}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>
          {content.refusals[error.code]?.action ?? content.goNext}
        </Button>
      {:else if onretry}
        <Button onclick={onretry}>{error.next === content.paths.here ? content.reload : content.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet moving(item: MovingItem)}
  <span class="name">{item.name}</span>
  {#if item.after !== item.name}<span class="note">{content.reachedAs(item.after)}</span>{/if}
{/snippet}

{#snippet accountLink()}
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own account page, not one of this app's routes -->
  <a class="link" href={content.paths.account}>{content.done.account}</a>
{/snippet}

<section class="move">
  {#if view.kind === "loading"}
    <h1 class="title">{content.title}</h1>
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    <h1 class="title">{content.title}</h1>
    {@render refusal(view.error, content.refusedTitle)}
  {:else if view.kind === "preview"}
    {@const preview = view.preview}
    <h1 class="title">{content.heading(preview.guest, preview.into)}</h1>
    <p class="intro">{preview.message}</p>

    <Card title={content.moves}>
      {#snippet actions()}
        <Popover label={content.stays.label} title={content.stays.title} closeLabel={content.stays.close} align="end">
          <ul class="lines">
            {#each content.stays.lines as line (line)}<li>{line}</li>{/each}
          </ul>
        </Popover>
      {/snippet}
      <ul class="lines">
        {#each countLines(preview.counts) as line (line.key)}<li>{line.words}</li>{/each}
        <li>{content.offers[preview.offers]}</li>
      </ul>
      {#if preview.machines.length > 0}
        <h3 class="label">{content.machines}</h3>
        <List items={preview.machines} key={(item) => item.name} label={content.machines} density="compact">
          {#snippet item(entry)}{@render moving(entry)}{/snippet}
        </List>
      {/if}
      {#if preview.apps.length > 0}
        <h3 class="label">{content.apps}</h3>
        <List
          items={preview.apps.map((name, index) => ({ name, index }))}
          key={(app) => String(app.index)}
          label={content.apps}
          density="compact"
        >
          {#snippet item(app)}<span class="name">{app.name}</span>{/snippet}
        </List>
      {/if}
      {#if preview.boards.length > 0}
        <h3 class="label">{content.boards}</h3>
        <List items={preview.boards} key={(item) => item.name} label={content.boards} density="compact">
          {#snippet item(entry)}{@render moving(entry)}{/snippet}
        </List>
      {/if}
    </Card>

    {#if preview.clashes.length > 0}
      <section class="clashes" aria-labelledby="{id}-clashes">
        <h2 class="subtitle" id="{id}-clashes">{content.clashes.title}</h2>
        <p class="note">{content.clashes.intro}</p>
        {#each preview.clashes as clash, index (keyOf(clash))}
          <fieldset class="clash">
            <legend class="label">{content.clashes.legend(clash.kind, clash.name)}</legend>
            {#each clash.choices as choice (choice)}
              <label class="choice">
                <input
                  class="radio"
                  type="radio"
                  name="{id}-clash-{index}"
                  value={choice}
                  checked={chosen[keyOf(clash)] === choice}
                  disabled={view.confirming}
                  onchange={() => choose(clash, choice)}
                  aria-labelledby="{id}-clash-{index}-{choice}-label"
                  aria-describedby="{id}-clash-{index}-{choice}-hint"
                />
                <span class="words">
                  <span class="label" id="{id}-clash-{index}-{choice}-label">{content.choices[choice].label}</span>
                  <span class="note" id="{id}-clash-{index}-{choice}-hint">
                    {content.choices[choice].hint(clash.kind, clash.both_as)}
                  </span>
                </span>
              </label>
            {/each}
            {#if chosen[keyOf(clash)] === "rename"}
              <Field
                label={content.clashes.renameLabel}
                hint={content.clashes.renameHint}
                required
                disabled={view.confirming}
                bind:value={renames[keyOf(clash)]}
              />
            {/if}
          </fieldset>
        {/each}
      </section>
    {/if}

    {#if view.error}{@render refusal(view.error, content.failed)}{/if}

    <div class="actions">
      {#if remaining > 0}<p class="note" role="status">{content.clashes.remaining(remaining)}</p>{/if}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own account page, not one of this app's routes -->
      <a class="link" href={content.paths.account}>{content.notNow}</a>
      <Button tone="accent" emphasis="solid" disabled={remaining > 0} busy={view.confirming} onclick={confirm}>
        {content.confirm}
      </Button>
    </div>
  {:else}
    {@const receipt = view.receipt}
    {@const left = countLines(receipt.left).filter((line) => line.n > 0)}
    <h1 class="title">{content.title}</h1>
    <Notice tone="success" title={content.done.title(receipt.into)} live>
      {content.done.body}
      {#snippet next()}{@render accountLink()}{/snippet}
    </Notice>
    <Card title={content.done.moved}>
      <ul class="lines">
        {#each countLines(receipt.moved) as line (line.key)}<li>{line.words}</li>{/each}
      </ul>
      <p class="note">{content.done.sessions(receipt.sessions_ended)}</p>
    </Card>
    {#if left.length > 0}
      <Card title={content.done.left}>
        <ul class="lines">
          {#each left as line (line.key)}<li>{line.words}</li>{/each}
        </ul>
      </Card>
    {/if}
    <Table
      caption={content.done.records}
      columns={[
        { key: "tenant", label: content.done.columns.tenant },
        { key: "seq", label: content.done.columns.seq, align: "end" },
        { key: "event", label: content.done.columns.event },
        { key: "detail", label: content.done.columns.detail },
      ]}
      rows={receipt.records}
      rowKey={(record) => `${record.tenant}:${record.seq}`}
      density="compact"
    >
      {#snippet cell(record, key)}
        {#if key === "tenant"}<code class="code">{record.tenant}</code>
        {:else if key === "seq"}{record.seq}
        {:else if key === "event"}<code class="code">{record.event}</code>
        {:else}<code class="code">{record.detail}</code>{/if}
      {/snippet}
    </Table>
  {/if}
</section>

<style>
  .move {
    display: grid;
    gap: var(--cl-space-s);
    max-inline-size: var(--cl-size-measure);
    margin-inline: auto;
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .title {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .subtitle {
    margin: 0;
    font: var(--cl-type-title);
  }

  .intro {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .label {
    margin: 0;
    font: var(--cl-type-label);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .lines {
    margin: 0;
    padding-inline-start: var(--cl-space-m);
  }

  .name {
    font: var(--cl-type-code);
  }

  .name + .note {
    margin-inline-start: var(--cl-space-2xs);
  }

  .clashes {
    display: grid;
    gap: var(--cl-space-s);
  }

  .clash {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
  }

  .clash > .label {
    padding: 0;
    margin-block-end: var(--cl-space-2xs);
  }

  .choice {
    display: flex;
    align-items: flex-start;
    gap: var(--cl-space-xs);
    min-block-size: var(--cl-size-target);
    padding: var(--cl-space-xs);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
    cursor: pointer;
  }

  .choice:has(.radio:checked) {
    border-color: var(--cl-color-accent-fg);
    background: var(--cl-color-accent-subtle);
  }

  .radio {
    margin: 0;
    margin-block-start: var(--cl-space-3xs);
    accent-color: var(--cl-color-accent-fill);
  }

  .words {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--cl-space-s);
  }

  .actions > .note {
    flex-basis: 100%;
    text-align: end;
  }

  .link {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }

  .code {
    font: var(--cl-type-code);
  }
</style>
