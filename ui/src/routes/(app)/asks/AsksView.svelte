<!-- AsksView: the asks' own page: what waits for the person, from every place the hub asks, laid out for a phone as much as a desk; each one answered once, on its own page or here for a machine joining. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import { ArrowRight } from "@lucide/svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import AsksList from "./AsksList.svelte";
  import { content as t } from "./content.ts";
  import { untold, type AsksState } from "./state.ts";

  interface Props {
    view: AsksState;
    busy?: boolean;
    error?: ApiError;
    oncode?: (code: string) => void;
    /** Opens another page of the app (Notifications). */
    onpage?: (path: string) => void;
  }

  let { view, busy = false, error, oncode, onpage }: Props = $props();
</script>

<main class="asks">
  <Reveal>
    <header class="head">
      <Visual kind="phone" size="medium" />
      <div class="words">
        <h1>{t.title}</h1>
        <p class="intro">{t.intro}</p>
      </div>
    </header>
  </Reveal>
  {#if view.kind === "loading"}
    <p class="intro">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>{view.error.message}</Notice>
  {:else}
    {#if untold(view.push)}
      <Notice tone="info" title={t.untold.title}>
        {t.untold.body}
        {#snippet next()}
          <Button interaction="go" icon={ArrowRight} iconAt="end" onclick={() => onpage?.(t.untold.path)}>{t.untold.action}</Button>
        {/snippet}
      </Notice>
    {/if}
    {#if view.answer.unread.length > 0}
      <Notice tone="warning" title={t.refusedTitle}>{t.unread}</Notice>
    {/if}
    {#if view.answer.asks.length === 0}
      <div class="empty">
        <Visual kind="empty" size="large" />
        <h2>{t.empty.title}</h2>
        <p class="intro">{t.empty.body}</p>
      </div>
    {:else}
      <p class="count">{t.count(view.answer.asks.length)}</p>
      <AsksList asks={view.answer.asks} {busy} {error} {oncode} />
    {/if}
  {/if}
</main>

<style>
  .asks {
    display: grid;
    gap: var(--cl-space-m);
    max-inline-size: var(--cl-size-measure);
    margin-inline: auto;
    padding: var(--cl-space-l) var(--cl-space-s);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-s);
  }

  .words {
    display: grid;
    gap: var(--cl-space-2xs);
  }

  h1,
  h2 {
    margin: 0;
    font: var(--cl-type-title);
  }

  .intro,
  .count {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .empty {
    display: grid;
    justify-items: center;
    gap: var(--cl-space-xs);
    text-align: center;
  }
</style>
