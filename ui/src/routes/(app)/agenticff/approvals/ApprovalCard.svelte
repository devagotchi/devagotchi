<!-- ApprovalCard: one request an agent waits on, laid out for a phone: what it will do (the exact step, whole), why, and how to undo it; who asked, on which board, and when; Approve and Deny under the thumb. "Approve always on this board" is a deliberate second step that says what it covers before it is given. A request that changed since the person first saw it asks to be read again before it can be answered. It draws; the page decides. -->
<script lang="ts">
  import { Check, Eye, Repeat, X } from "@lucide/svelte";
  import type { ApiError } from "../../../../api/call.ts";
  import type { ApprovalView, SuggestionView } from "../../../../api/generated/agenticff.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import { content as t } from "./content.ts";
  import { keyOf, offersAlways, type Choice } from "./state.ts";

  interface Props {
    approval: ApprovalView;
    /** The hub's clock when the list was read, in milliseconds. */
    now: number;
    /** It changed since the person first saw it: read it again before answering. */
    changed?: boolean;
    /** A link pointed here (`#<project>-<id>`): it stands out. */
    linked?: boolean;
    /** The person keeps approving this exact step on this board. */
    suggestion?: SuggestionView;
    /** The answer being sent for it. */
    busy?: Choice;
    /** The hub refused the last answer, and it still waits. */
    refusal?: ApiError;
    ondecide?: (choice: Choice) => void;
    onreread?: () => void;
  }

  let { approval, now, changed = false, linked = false, suggestion, busy, refusal, ondecide, onreread }: Props = $props();

  const key = $derived(keyOf(approval));
  const titleId = $derived(`${key}-title`);
  const alwaysId = $derived(`${key}-always`);
  const sending = $derived(busy !== undefined);

  /** Whether the "approve always" step is open. */
  let confirming = $state(false);
</script>

<article class="ask" id={key} tabindex="-1" aria-labelledby={titleId} data-linked={linked || undefined}>
  <Card emphasis={linked ? "raised" : "flat"}>
    <div class="body">
      <header class="head">
        {#if approval.kind}
          <span><Badge tone="pending">{t.card.kind(approval.kind, approval.target)}</Badge></span>
        {/if}
        <h3 class="title" id={titleId}>{approval.title}</h3>
        <p class="meta">
          <span>{t.card.asks(approval.asked_by)}</span>
          <span>{t.card.board(approval.project)}</span>
          <time datetime={new Date(approval.asked_at).toISOString()} title={t.exact(approval.asked_at)}>{t.card.asked(approval.asked_at, now)}</time>
        </p>
      </header>

      {#if approval.parts}
        <dl class="facts">
          <div class="fact">
            <dt>{t.card.what}</dt>
            <dd><pre class="step"><code>{approval.parts.what}</code></pre></dd>
          </div>
          <div class="fact">
            <dt>{t.card.why}</dt>
            <dd>{approval.parts.why}</dd>
          </div>
          <div class="fact">
            <dt>{t.card.undo}</dt>
            <dd>{approval.parts.undo}</dd>
          </div>
        </dl>
      {:else}
        <div class="fact">
          <p class="label">{t.card.whole}</p>
          <p class="whole">{approval.description}</p>
        </div>
      {/if}

      {#if suggestion}
        <p class="keeps">{t.card.keeps(suggestion.approved)}</p>
      {/if}

      {#if refusal}
        <Notice tone="danger" title={t.refusals[refusal.code] ?? t.notDecided} live>{refusal.message}</Notice>
      {/if}

      {#if changed}
        <Notice tone="warning" title={t.card.changed.title} live>
          {t.card.changed.body}
          {#snippet next()}
            <Button icon={Eye} aria-describedby={titleId} onclick={() => onreread?.()}>{t.card.changed.action}</Button>
          {/snippet}
        </Notice>
      {:else}
        <div class="answer">
          <Button tone="accent" emphasis="solid" icon={Check} busy={busy === "approve"} disabled={sending} aria-describedby={titleId} onclick={() => ondecide?.("approve")}>
            {t.card.approve}
          </Button>
          <Button tone="danger" icon={X} busy={busy === "deny"} disabled={sending} aria-describedby={titleId} onclick={() => ondecide?.("deny")}>
            {t.card.deny}
          </Button>
        </div>
        {#if offersAlways(approval)}
          <div class="more">
            <Button
              emphasis="quiet"
              icon={Repeat}
              disabled={sending}
              aria-expanded={confirming}
              aria-controls={alwaysId}
              aria-describedby={titleId}
              onclick={() => (confirming = !confirming)}
            >
              {t.always.open}
            </Button>
          </div>
          <div class="always" id={alwaysId} role="group" aria-labelledby={`${alwaysId}-title`} hidden={!confirming}>
            <p class="always-title" id={`${alwaysId}-title`}>{t.always.title}</p>
            <p class="always-body">{t.always.body(approval.project)}</p>
            <div class="answer wide">
              <Button tone="accent" icon={Repeat} busy={busy === "always"} disabled={sending} aria-describedby={titleId} onclick={() => ondecide?.("always")}>
                {t.always.confirm}
              </Button>
              <Button emphasis="quiet" disabled={sending} onclick={() => (confirming = false)}>{t.always.cancel}</Button>
            </div>
          </div>
        {/if}
      {/if}
    </div>
  </Card>
</article>

<style>
  /* The card a link points at is lit, and stops clear of the top of the screen. */
  .ask {
    scroll-margin-block-start: var(--cl-space-l);
    border-radius: var(--cl-radius-l);
    outline: var(--cl-line-thick) solid var(--cl-color-none);
    outline-offset: var(--cl-focus-offset);
    transition: outline-color var(--cl-duration-normal) var(--cl-easing-standard);
  }

  .ask[data-linked] {
    outline-color: var(--cl-color-accent-fg);
  }

  .ask:focus-visible {
    outline-color: var(--cl-color-border-focus);
  }

  .body {
    display: grid;
    gap: var(--cl-space-s);
    min-inline-size: 0;
  }

  .head {
    display: grid;
    gap: var(--cl-space-3xs);
    justify-items: start;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .head > * {
    max-inline-size: 100%;
  }

  .title {
    margin: 0;
    font: var(--cl-type-title);
    overflow-wrap: anywhere;
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-xs);
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .facts {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
  }

  .fact {
    display: grid;
    gap: var(--cl-space-3xs);
    min-inline-size: 0;
  }

  dt,
  .label {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  /* The exact step, whole: it wraps on a phone, never cut short and never scrolled out of sight. */
  .step {
    margin: 0;
    padding: var(--cl-space-xs) var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-s);
    background: var(--cl-color-bg-soft);
    font: var(--cl-type-code);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .step code {
    font: inherit;
  }

  /* A description that does not read one way, as the agent wrote it. */
  .whole {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .keeps {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  /* Approve and Deny side by side when they fit, each a full row on a narrow phone. */
  .answer {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14ch), 1fr));
    gap: var(--cl-space-xs);
  }

  /* Longer words: side by side only where both fit whole. */
  .answer.wide {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 22ch), 1fr));
  }

  .more {
    display: flex;
  }

  .always {
    display: grid;
    gap: var(--cl-space-xs);
    padding: var(--cl-space-s);
    border-inline-start: var(--cl-line-thick) solid var(--cl-color-accent-fg);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-accent-subtle);
  }

  .always[hidden] {
    display: none;
  }

  .always-title {
    margin: 0;
    font: var(--cl-type-label);
  }

  .always-body {
    margin: 0;
  }
</style>
