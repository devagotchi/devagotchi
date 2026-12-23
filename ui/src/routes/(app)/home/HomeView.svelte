<!-- HomeView: the person's dashboard. Getting started, guided until it is done; four figures (machines online, AI calls, how many succeeded, AI apps connected); what the AI used, tool by tool; the machines and where each is; and what the AI did, newest first, as it happens. Connecting an AI opens its guide; running a first command opens what to ask. -->
<script lang="ts">
  import { fly } from "svelte/transition";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import ConnectionMap from "#coldlight/patterns/ConnectionMap/ConnectionMap.svelte";
  import BarChart from "#coldlight/primitives/BarChart/BarChart.svelte";
  import CountUp from "#coldlight/primitives/CountUp/CountUp.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Pulse from "#coldlight/primitives/Pulse/Pulse.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import Sparkline from "#coldlight/primitives/Sparkline/Sparkline.svelte";
  import Checklist from "./Checklist.svelte";
  import Offers from "./Offers.svelte";
  import AsksList from "../asks/AsksList.svelte";
  import type { ApiError } from "../../../api/call.ts";
  import ConnectGuide from "./ConnectGuide.svelte";
  import { content } from "./content.ts";
  import { setUp, stepsOf, statusTone, successRate, type CatalogState, type HomeState } from "./state.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";

  interface Props {
    view: HomeState;
    /** The domain's pages, as tabs. */
    nav?: PageNav;
    catalog: CatalogState;
    /** Now, in ms: the clock times are shown against. */
    now: number;
    /** The guide is wanted: the page reads the catalog. */
    onguide?: () => void;
    /** Reads the hub again after a refusal. */
    onretry?: () => void;
    /** Goes to one of the hub's pages. */
    onpage?: (path: string) => void;
    /** Approves a machine waiting to join, with the code it shows. */
    onapprove?: (code: string) => void;
    /** An approval is running. */
    approving?: boolean;
    /** Why the last approval was refused. */
    approveError?: ApiError;
    /** The answer to the offer to make the same login elsewhere is being kept. */
    answering?: boolean;
    /** The person answered that offer. */
    onpropagate?: (answer: "yes" | "no") => void;
  }

  let {
    view,
    nav,
    catalog,
    now,
    onguide,
    onretry,
    onpage,
    onapprove,
    approving = false,
    approveError,
    answering = false,
    onpropagate,
  }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view.dashboard : undefined);
  const steps = $derived(shown ? stepsOf(shown, content.machineTools) : undefined);
  const allDone = $derived(steps ? setUp(steps) : false);
  const online = $derived(shown?.machines.machines.filter((machine) => machine.status === "online").length ?? 0);
  const bars = $derived(
    (shown?.activity.tools ?? []).map((tool) => ({ label: tool.tool, value: tool.calls, valueText: content.tools.calls(tool.calls) })),
  );
  // Calls in each ten minutes of the last two hours, oldest first, from the recent calls.
  const pace = $derived.by(() => {
    const buckets = Array.from({ length: 12 }, () => 0);
    for (const call of shown?.activity.recent ?? []) {
      const ago = Math.floor((now - new Date(call.at).getTime()) / 600_000);
      if (ago >= 0 && ago < 12) buckets[11 - ago] = (buckets[11 - ago] ?? 0) + 1;
    }
    return buckets;
  });
  const host = $derived(typeof window === "undefined" ? "" : window.location.host);
  const firstMachine = $derived(shown?.machines.machines.find((machine) => machine.status === "online")?.name ?? content.asks.anyMachine);

  let guideOpen = $state(false);
  let asksOpen = $state(false);

  function guide() {
    guideOpen = true;
    onguide?.();
  }
</script>

{#snippet status()}
  {#if view.kind === "shown"}
    <span title={content.updated(content.ago(new Date(view.at).toISOString(), now))}><Pulse label={content.live} /></span>
  {/if}
{/snippet}

{#snippet help()}
  <p class="muted">{content.help}</p>
{/snippet}

<PageShell title={content.welcome(shown?.session.name ?? null)} summary={content.summary} {nav} {status} helpLabel={content.how} {help}>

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
    {#if shown.profile && !shown.profile.username}
      <Notice tone="info" title={content.finish.title}>
        {content.finish.body}
        {#snippet next()}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own welcome page -->
          <a href={content.finish.path}>{content.finish.action}</a>
        {/snippet}
      </Notice>
    {/if}

    <Offers profile={shown.profile} builtin={shown.session.builtin} propagation={shown.propagation} {answering} {onpropagate} />

    {#if shown.asks && shown.asks.asks.length > 0}
      <Card title={content.waiting.title} emphasis="raised">
        <AsksList asks={shown.asks.asks.slice(0, 3)} busy={approving} error={approveError} oncode={onapprove} />
        {#if shown.asks.asks.length > 3}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own asks page -->
          <a href={content.waiting.all.path}>{content.waiting.all.label(shown.asks.asks.length)}</a>
        {/if}
      </Card>
    {/if}

    {#if !allDone}
      <Checklist {steps} onconnect={guide} onasks={() => (asksOpen = true)} {onpage} />
    {:else}
      <p class="done" role="status">{content.start.allDone}</p>
    {/if}

    <Reveal step={1}>
      <dl class="stats">
        <div class="stat">
          <dt>{content.stats.machines}</dt>
          <dd><CountUp value={online} suffix=" of {shown.machines.machines.length}" /></dd>
        </div>
        <div class="stat">
          <dt>{content.stats.calls}</dt>
          <dd><CountUp value={shown.activity.calls} /></dd>
          <dd class="pace"><Sparkline values={pace} label={content.pace.label} valueText={content.pace.valueText(pace[11] ?? 0)} tone="live" /></dd>
        </div>
        <div class="stat">
          <dt>{content.stats.success}</dt>
          <dd><CountUp value={successRate(shown.activity.calls, shown.activity.failed)} suffix="%" /></dd>
        </div>
        <div class="stat">
          <dt>{content.stats.apps}</dt>
          <dd><CountUp value={shown.apps.apps.length} /></dd>
        </div>
      </dl>
    </Reveal>

    <Reveal step={2}>
      <Card title={content.map.title}>
        <ConnectionMap
          label={content.map.title}
          summary={content.map.summary(shown.apps.apps.length, shown.machines.machines.length, online)}
          person={{ id: "you", title: shown.session.name ?? content.map.you, detail: content.map.signedIn }}
          apps={shown.apps.apps.map((app) => ({ id: `app-${app.id}`, title: app.name, detail: content.map.connected }))}
          hub={{ id: "hub", title: content.map.hub, detail: host }}
          machines={shown.machines.machines.map((machine) => ({
            id: `machine-${machine.name}`,
            title: machine.name,
            detail: content.machines.status[machine.status] ?? machine.status,
            live: machine.status === "online",
          }))}
        />
      </Card>
    </Reveal>

    <Reveal step={3}>
    <div class="columns">
      <Card title={content.tools.title} description={content.tools.description}>
        {#if shown.activity.tools.length === 0}
          <div class="empty"><Visual kind="ai" size="small" /><p class="muted">{content.tools.empty}</p></div>
        {:else}
          <BarChart label={content.tools.title} {bars} />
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
              <Visual kind="machine" size="small" />
              <strong>{content.machines.empty.title}</strong>
              <span class="muted">{content.machines.empty.body}</span>
            </div>
          {/snippet}
        </List>
      </Card>
    </div>
    </Reveal>

    <Reveal step={4}>
    <Card title={content.activity.title}>
      <List items={shown.activity.recent} key={(call) => String(call.seq)} label={content.activity.label} density="compact">
        {#snippet item(call)}
          <div class="call" in:fly={{ y: -8, duration: 240 }} data-seq={call.seq}>
            <span class="dot" class:failed={call.failed} aria-hidden="true"></span>
            <code class="tool">{call.tool}</code>
            <span class="facts">
              <span class="small">{content.activity.took(call.cost.duration_ms)}</span>
              <Badge tone={call.failed ? "danger" : "success"}>{call.failed ? content.activity.failed : content.activity.ok}</Badge>
              <time class="small when" datetime={call.at}>{content.ago(call.at, now)}</time>
            </span>
          </div>
        {/snippet}
        {#snippet empty()}
          <div class="empty">
            <Visual kind="connect" size="small" />
            <strong>{content.activity.empty.title}</strong>
            <span class="muted">{content.activity.empty.body}</span>
          </div>
        {/snippet}
      </List>
    </Card>
    </Reveal>
  {/if}
</PageShell>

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
  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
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
    align-content: start;
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    box-shadow: var(--cl-elevation-raised);
  }

  .stat dt {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .stat dd {
    margin: 0;
    font: var(--cl-type-title);
    font-weight: var(--cl-weight-bold);
  }

  .stat dd.pace {
    font: var(--cl-type-small);
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(36ch, 1fr));
    gap: var(--cl-space-m);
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

  /* The dot and the tool, then how long, how it went and when, on one line while the tool keeps
     room to read (12ch); narrower, as on a phone or in a wider font, those three wrap under it to
     the line's end, and a tool's name too long for the line breaks rather than pushing the page
     wider (ui.md Q16). No breakpoint: the line decides. */
  .call {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-xs);
    align-items: center;
  }

  .facts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
    justify-content: flex-end;
    margin-inline-start: auto;
  }

  .dot {
    flex: none;
    inline-size: var(--cl-space-2xs);
    block-size: var(--cl-space-2xs);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-success-fg);
  }

  .dot.failed {
    background: var(--cl-color-danger-fg);
  }

  .tool {
    flex: 999 1 12ch;
    min-inline-size: 0;
    font-family: var(--cl-font-mono);
    overflow-wrap: anywhere;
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
</style>
