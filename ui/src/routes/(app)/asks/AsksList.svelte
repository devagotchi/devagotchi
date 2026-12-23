<!-- AsksList: every ask the engine listed (asks_list), the same on Home and on its own page: what is asked, by which AI, on which machine, until when; a machine joining is approved here with the code it shows (machines_approve), everything else opens its one page. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type { Ask } from "../../../api/generated/input.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Pulse from "#coldlight/primitives/Pulse/Pulse.svelte";
  import { content as t } from "./content.ts";

  interface Props {
    asks: Ask[];
    busy?: boolean;
    error?: ApiError;
    /** Approve a machine joining with the code it shows. */
    oncode?: (code: string) => void;
  }

  let { asks, busy = false, error, oncode }: Props = $props();

  let codes = $state<Record<string, string>>({});

  const visual = (ask: Ask) => (ask.kind === "join" || ask.machine ? "machine" : ask.kind === "approval" ? "ai" : "person");

  function approve(event: SubmitEvent, ask: Ask) {
    event.preventDefault();
    const code = (codes[ask.id] ?? "").trim();
    if (code) oncode?.(code);
  }
</script>

{#if error}
  <Notice tone="danger" title={t.refusedTitle} live>{error.message}</Notice>
{/if}
<ul class="list">
  {#each asks as ask (ask.id)}
    <li class="ask" data-kind={ask.kind}>
      <Visual kind={visual(ask)} size="small" />
      <div class="words">
        <span class="kind"><Badge>{t.kinds[ask.kind]}</Badge></span>
        <strong class="title">{ask.title}</strong>
        {#if ask.detail}<code class="detail">{ask.detail}</code>{/if}
        <span class="meta">
          {#if ask.asked_by}<span>{t.askedBy(ask.asked_by)}</span>{/if}
          {#if ask.expires_at}<Pulse label={t.ends(ask.expires_at)} tone="pending" />{/if}
        </span>
      </div>
      {#if ask.answer === "code"}
        <form class="act" onsubmit={(event) => approve(event, ask)}>
          <Field label={t.code} width="fit" autocomplete="off" required bind:value={() => codes[ask.id] ?? "", (value) => (codes[ask.id] = String(value ?? ""))} />
          <Button tone="accent" type="submit" {busy}>{t.approve}</Button>
        </form>
      {:else}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the ask's own page, given by the engine -->
        <a class="open" href={ask.page} data-sveltekit-reload>{t.open}</a>
      {/if}
    </li>
  {/each}
</ul>

<style>
  .list {
    display: grid;
    gap: var(--cl-space-s);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* The picture, the words, then the answer, on one line while the words keep room to read
     (16ch); narrower, as on a phone, the answer wraps under them to the line's end, in the thumb's
     reach, and never squeezes them (ui.md Q16). No breakpoint: the line decides. */
  .ask {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
    align-items: center;
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    box-shadow: var(--cl-elevation-rest);
  }

  .words {
    display: grid;
    flex: 999 1 16ch;
    gap: var(--cl-space-3xs);
    min-inline-size: 0;
  }

  .title {
    font: var(--cl-type-label);
  }

  .detail {
    overflow-wrap: anywhere;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .act {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: flex-end;
    justify-content: flex-end;
    margin-inline-start: auto;
  }

  /* The way to its page: a button-like link, flat with depth, rising under a pointer. */
  .open {
    display: inline-flex;
    align-items: center;
    margin-inline-start: auto;
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-action-fill);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-action-fill);
    color: var(--cl-color-action-on-fill);
    font: var(--cl-type-label);
    text-decoration: none;
    box-shadow: var(--cl-elevation-rest);
    transition:
      box-shadow var(--cl-duration-fast) var(--cl-easing-standard),
      translate var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .open:hover {
    box-shadow: var(--cl-elevation-lift);
    translate: 0 calc(-1 * var(--cl-line-thin));
  }

  /* A machine joining or a root step: the accent's edge, so the important ones stand out. */
  .ask:is([data-kind="join"], [data-kind="root_step"]) {
    border-color: var(--cl-color-accent-fg);
  }
</style>
