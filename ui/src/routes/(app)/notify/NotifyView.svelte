<!-- NotifyView: the person's notifications: turning this device on or off and proving it with a test (PushOptIn), and the phone app, where what waits for them, their machines and their boards open like an app. It draws; +page.svelte reads the hub and the browser and acts. -->
<script lang="ts">
  import { ArrowRight } from "@lucide/svelte";
  import type { PushOptInOutcome } from "#coldlight/patterns/PushOptIn/PushOptIn.variants.ts";
  import PushOptIn from "#coldlight/patterns/PushOptIn/PushOptIn.svelte";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import { content as t } from "./content.ts";
  import type { NotifyState } from "./state.ts";

  interface Props {
    view: NotifyState;
    busy?: boolean;
    testing?: boolean;
    outcome?: PushOptInOutcome;
    onchange?: (on: boolean) => void;
    ontest?: () => void;
    onretry?: () => void;
    /** Opens one of the hub's own pages (the phone app, approvals). */
    onpage?: (path: string) => void;
  }

  let { view, busy = false, testing = false, outcome, onchange, ontest, onretry, onpage }: Props = $props();
</script>

<main class="notify">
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
    <p class="intro" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        <Button onclick={() => onretry?.()}>{t.retry}</Button>
      {/snippet}
    </Notice>
  {:else}
    <PushOptIn state={view.device} words={t.push} {busy} {testing} {outcome} {onchange} {ontest} />
  {/if}
  <Card title={t.phone.title} description={t.phone.body}>
    {#snippet actions()}
      <Button interaction="go" icon={ArrowRight} iconAt="end" onclick={() => onpage?.("/app")}>{t.phone.app}</Button>
      <Button emphasis="quiet" interaction="go" icon={ArrowRight} iconAt="end" onclick={() => onpage?.("/approvals")}>{t.phone.approvals}</Button>
    {/snippet}
  </Card>
</main>

<style>
  .notify {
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

  h1 {
    margin: 0;
    font: var(--cl-type-title);
  }

  .intro {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }
</style>
