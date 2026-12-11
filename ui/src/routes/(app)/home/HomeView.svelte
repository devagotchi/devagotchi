<!-- HomeView: the person's dashboard. Getting started, guided until it is done; four figures (machines online, AI calls, how many succeeded, AI apps connected); what the AI used, tool by tool; the machines and where each is; and what the AI did, newest first, as it happens. Connecting an AI opens its guide; running a first command opens what to ask. -->
<script lang="ts">
  import { fly } from "svelte/transition";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Meter from "#coldlight/primitives/Meter/Meter.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Checklist from "./Checklist.svelte";
  import ConnectGuide from "./ConnectGuide.svelte";
  import { content } from "./content.ts";
  import { stepsOf, statusTone, successRate, type CatalogState, type HomeState } from "./state.ts";

  interface Props {
    view: HomeState;
    catalog: CatalogState;
    /** Now, in ms: the clock times are shown against. */
    now: number;
    /** The guide is wanted: the page reads the catalog. */
    onguide?: () => void;
    /** Reads the hub again after a refusal. */
    onretry?: () => void;
    /** Goes to one of the hub's pages. */
    onpage?: (path: string) => void;
  }

  let { view, catalog, now, onguide, onretry, onpage }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view.dashboard : undefined);
  const steps = $derived(shown ? stepsOf(shown, content.machineTools) : undefined);
  const allDone = $derived(steps ? steps.connect && steps.machine && steps.run : false);
  const online = $derived(shown?.machines.machines.filter((machine) => machine.status === "online").length ?? 0);
  const busiest = $derived(Math.max(1, ...(shown?.activity.tools.map((tool) => tool.calls) ?? [])));
  const firstMachine = $derived(shown?.machines.machines.find((machine) => machine.status === "online")?.name ?? content.asks.anyMachine);

  let guideOpen = $state(false);
  let asksOpen = $state(false);

  function guide() {
    guideOpen = true;
    onguide?.();
  }
</script>

<div class="home">
  <header class="top">
    <div>
      <h1 class="title">{content.welcome(shown?.session.name ?? null)}</h1>
      <p class="muted">{content.intro}</p>
    </div>
    {#if view.kind === "shown"}
      <span class="live" title={content.updated(content.ago(new Date(view.at).toISOString(), now))}>
        <span class="pulse" aria-hidden="true"></span>{content.live}
      </span>
    {/if}
  </header>

  {#if view.kind === "loading"}
    <p class="muted" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={content.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        {#if view.error.code === "sign_in_required"}
          <Button tone="accent" onclick={() => onpage?.(content.paths.signIn)}>{content.signIn}</Button>
        {:else}
          <Button onclick={onretry}>{content.retry}</Button>
        {/if}
      {/snippet}
    </Notice>
  {:else if shown && steps}
    {#if !allDone}
      <Checklist {steps} onconnect={guide} onasks={() => (asksOpen = true)} {onpage} />
    {:else}
      <p class="done" role="status">{content.start.allDone}</p>
    {/if}

    <dl class="stats">
      <div class="stat">
        <dt>{content.stats.machines}</dt>
        <dd>{content.stats.machinesOf(online, shown.machines.machines.length)}</dd>
      </div>
      <div class="stat">
        <dt>{content.stats.calls}</dt>
        <dd>{shown.activity.calls.toLocaleString("en")}</dd>
      </div>
      <div class="stat">
        <dt>{content.stats.success}</dt>
        <dd>{content.stats.successRate(successRate(shown.activity.calls, shown.activity.failed))}</dd>
      </div>
      <div class="stat">
        <dt>{content.stats.apps}</dt>
        <dd>{shown.apps.apps.length}</dd>
      </div>
    </dl>

    <div class="columns">
      <Card title={content.tools.title} description={content.tools.description}>
        {#if shown.activity.tools.length === 0}
          <p class="muted">{content.tools.empty}</p>
        {:else}
          <div class="meters">
            {#each shown.activity.tools as tool (tool.tool)}
              <Meter
                label={tool.tool}
                value={tool.calls}
                max={busiest}
                valueText={content.tools.calls(tool.calls)}
                tone={tool.failed > 0 ? "warning" : "accent"}
              />
            {/each}
          </div>
        {/if}
      </Card>

      <Card title={content.machines.title}>
        {#snippet actions()}
          <Button emphasis="outline" onclick={() => onpage?.(content.paths.addMachine)}>{content.machines.add}</Button>
        {/snippet}
        <List items={shown.machines.machines} key={(machine) => machine.name} label={content.machines.label}>
          {#snippet item(machine)}
            <div class="machine" data-machine={machine.name}>
              <div class="words">
                <strong>{machine.name}</strong>
                <span class="small">
                  {[
                    machine.build ? content.machines.build(machine.build) : "",
                    machine.enrolled_at ? content.machines.joined(content.ago(new Date(machine.enrolled_at * 1000).toISOString(), now)) : "",
                  ]
                    .filter(Boolean)
                    .join(" · ")}
                </span>
                {#if machine.status !== "online" && machine.next}
                  <span class="small">{machine.next}</span>
                {/if}
              </div>
              <Badge tone={statusTone(machine.status)}>{content.machines.status[machine.status] ?? machine.status}</Badge>
            </div>
          {/snippet}
          {#snippet empty()}
            <div class="empty">
              <strong>{content.machines.empty.title}</strong>
              <span class="muted">{content.machines.empty.body}</span>
            </div>
          {/snippet}
        </List>
      </Card>
    </div>

    <Card title={content.activity.title}>
      <List items={shown.activity.recent} key={(call) => String(call.seq)} label={content.activity.label} density="compact">
        {#snippet item(call)}
          <div class="call" in:fly={{ y: -8, duration: 240 }} data-seq={call.seq}>
            <span class="dot" class:failed={call.failed} aria-hidden="true"></span>
            <code class="tool">{call.tool}</code>
            <span class="small">{content.activity.took(call.cost.duration_ms)}</span>
            <Badge tone={call.failed ? "danger" : "success"}>{call.failed ? content.activity.failed : content.activity.ok}</Badge>
            <time class="small when" datetime={call.at}>{content.ago(call.at, now)}</time>
          </div>
        {/snippet}
        {#snippet empty()}
          <div class="empty">
            <strong>{content.activity.empty.title}</strong>
            <span class="muted">{content.activity.empty.body}</span>
          </div>
        {/snippet}
      </List>
    </Card>
  {/if}
</div>

<ConnectGuide bind:open={guideOpen} {catalog} onretry={onguide} />

<Dialog bind:open={asksOpen} title={content.asks.title} description={content.asks.description} closeLabel={content.asks.close}>
  <ul class="asks">
    {#each content.asks.prompts(firstMachine) as prompt (prompt)}
      <li><Code code={prompt} copyLabel={content.guide.copy} copiedLabel={content.guide.copied} copyFailedLabel={content.guide.copyFailed} /></li>
    {/each}
  </ul>
  {#snippet actions()}
    <Button tone="accent" onclick={() => (asksOpen = false)}>{content.asks.close}</Button>
  {/snippet}
</Dialog>

<style>
  .home {
    display: grid;
    gap: var(--cl-space-m);
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .top {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
    align-items: flex-start;
    justify-content: space-between;
  }

  .title {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-text-muted);
  }

  .small {
    font: var(--cl-type-small);
    color: var(--cl-color-text-muted);
  }

  .live {
    display: inline-flex;
    gap: var(--cl-space-2xs);
    align-items: center;
    padding: var(--cl-space-3xs) var(--cl-space-xs);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-success-subtle);
    font: var(--cl-type-label);
  }

  .pulse {
    inline-size: var(--cl-space-xs);
    block-size: var(--cl-space-xs);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-success);
    animation: pulse calc(var(--cl-duration-normal) * 8) var(--cl-easing-standard) infinite alternate;
  }

  @keyframes pulse {
    to {
      opacity: var(--cl-opacity-disabled);
    }
  }

  .done {
    margin: 0;
    padding: var(--cl-space-xs) var(--cl-space-s);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-success-subtle);
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(18ch, 1fr));
    gap: var(--cl-space-s);
    margin: 0;
  }

  .stat {
    display: grid;
    gap: var(--cl-space-3xs);
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-surface);
  }

  .stat dt {
    font: var(--cl-type-small);
    color: var(--cl-color-text-muted);
  }

  .stat dd {
    margin: 0;
    font: var(--cl-type-title);
    font-weight: var(--cl-weight-bold);
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(36ch, 1fr));
    gap: var(--cl-space-m);
  }

  .meters {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .machine {
    display: flex;
    gap: var(--cl-space-s);
    align-items: center;
    justify-content: space-between;
  }

  .words,
  .empty {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .call {
    display: grid;
    grid-template-columns: auto 1fr auto auto auto;
    gap: var(--cl-space-xs);
    align-items: center;
  }

  .dot {
    inline-size: var(--cl-space-2xs);
    block-size: var(--cl-space-2xs);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-success);
  }

  .dot.failed {
    background: var(--cl-color-danger);
  }

  .tool {
    font-family: var(--cl-font-mono);
  }

  .when {
    min-inline-size: 12ch;
    text-align: end;
  }

  .asks {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .pulse {
      animation: none;
    }
  }
</style>
