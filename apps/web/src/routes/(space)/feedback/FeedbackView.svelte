<!-- FeedbackView: the person's feedback (a title, their own words, and the summary the hub adds, every part editable) and the button that opens the owner's address with it, in each state the page can be in. The hub sends nothing: the person's own browser or email app does. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type { FeedbackDraft } from "../../../api/generated/feedback.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import { content } from "./content.ts";
  import { sendTo } from "./send.ts";

  export type FeedbackState = { kind: "loading" } | { kind: "refused"; error: ApiError } | { kind: "ready"; draft: FeedbackDraft };

  interface Props {
    view: FeedbackState;
    /** Opens the address with the feedback filled in: the person's browser or email app sends it. */
    onsend?: (url: string) => void;
    /** Copies the text, for a form the page cannot fill or a hub with nowhere to send. */
    oncopy?: (text: string) => void;
    /** Reads the draft again. */
    onretry?: () => void;
    /** Goes to a page of the hub's a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, onsend, oncopy, onretry, onnext }: Props = $props();

  let title = $state("");
  let words = $state("");
  let summary = $state("");
  let copied = $state(false);

  // The engine's title and summary start the form once the draft is read; from then on the
  // person's edits are kept, until another draft arrives.
  let seededFrom: FeedbackDraft | undefined;
  $effect.pre(() => {
    if (view.kind === "ready" && view.draft !== seededFrom) {
      seededFrom = view.draft;
      title = view.draft.title;
      summary = view.draft.summary;
    }
  });

  const body = $derived(content.body(words, summary));

  /** A `next` that is one of the hub's pages, rather than words to read. */
  const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");

  function send(event: SubmitEvent) {
    event.preventDefault();
    if (view.kind !== "ready" || !title.trim()) return;
    const url = sendTo(view.draft, title, body);
    if (url) onsend?.(url);
  }

  function copy() {
    oncopy?.(`${title.trim()}\n\n${body}`);
    copied = true;
  }
</script>

{#snippet refusal(error: ApiError)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? content.refusedTitle} live>
    {error.message}{#if error.next && !isPage(error.next)}&nbsp;{error.next}{/if}
    {#snippet next()}
      {#if isPage(error.next) && !error.next.startsWith(content.paths.here)}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>
          {content.refusals[error.code]?.action ?? content.goNext}
        </Button>
      {:else if onretry}
        <Button onclick={onretry}>{content.refusals[error.code]?.action ?? content.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

<section class="feedback">
  <h1 class="title">{content.title}</h1>
  <p class="intro">{content.intro}</p>

  {#if view.kind === "loading"}
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error)}
  {:else}
    <Card>
      <form class="form" onsubmit={send}>
        <Field label={content.fields.title} bind:value={title} maxlength={200} required />
        <Field label={content.fields.words} hint={content.fields.wordsHint} multiline bind:value={words} />
        <Field label={content.fields.summary} hint={content.fields.summaryHint} multiline bind:value={summary} />
        {#if view.draft.address}
          <p class="note">{content.goes[view.draft.kind](view.draft.address)} {content.sendsNothing}</p>
          <div class="actions">
            <Button type="submit" tone="accent" emphasis="solid" disabled={!title.trim()}>
              {content.send[view.draft.kind]}
            </Button>
            {#if view.draft.kind === "web"}
              <Button onclick={copy}>{copied ? content.copied : content.copy}</Button>
            {/if}
          </div>
        {:else}
          <Notice tone="warning" title={content.noAddress.title}>{content.noAddress.body}</Notice>
          <div class="actions">
            <Button onclick={copy}>{copied ? content.copied : content.copy}</Button>
          </div>
        {/if}
      </form>
    </Card>
  {/if}
</section>

<style>
  .feedback {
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

  .intro {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  /* Where it goes names the whole address, which has no space to break at: it breaks anywhere
     rather than widening the form past a phone's side (ui.md Q16). */
  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
    overflow-wrap: anywhere;
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }
</style>
