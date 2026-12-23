<!-- CallsView: the hub's build, the dev stats switch, each call's hops, and the diagnostics export, in each state the screen can be in. -->
<script lang="ts">
  import type { ApiError } from "../../../../api/call.ts";
  import type { Cost, DevStats, DiagnosticsMade, TokensAnswer } from "../../../../api/generated/ops.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import { content } from "./content.ts";
  import { hopSteps, hopsText, ms, took } from "../hops.ts";
  import Waterfall from "#coldlight/primitives/Waterfall/Waterfall.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";

  export type ExportState =
    | { kind: "making" }
    | { kind: "made"; made: DiagnosticsMade; canShare: boolean }
    | { kind: "refused"; error: ApiError };

  export type CallsState =
    | { kind: "loading" }
    | { kind: "refused"; error: ApiError }
    | { kind: "shown"; stats: DevStats; tokens: TokensAnswer; switching?: boolean; exported?: ExportState };

  interface Props {
    /** The domain's pages, as tabs. */
    nav?: PageNav;
    view: CallsState;
    /** Switches dev stats on or off. */
    ontoggle?: (on: boolean) => void;
    /** Makes one diagnostics bundle. */
    onexport?: () => void;
    /** Saves the bundle made as a file. */
    onsave?: (made: DiagnosticsMade) => void;
    /** Offers the bundle to the phone's share sheet. */
    onshare?: (made: DiagnosticsMade) => void;
    /** Reads it all again. */
    onretry?: () => void;
    /** Goes to a page of the hub's a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, nav, ontoggle, onexport, onsave, onshare, onretry, onnext }: Props = $props();

  const tokensOf = (cost: Cost) => cost.text_tokens + cost.visual_tokens;
  const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");
</script>

{#snippet refusal(error: ApiError, retry?: () => void)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? content.refusedTitle} live>
    {error.message}{#if error.next && !isPage(error.next)}&nbsp;{error.next}{/if}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== content.paths.here}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>
          {content.refusals[error.code]?.action ?? content.goNext}
        </Button>
      {:else if retry}
        <Button onclick={retry}>{content.refusals[error.code]?.action ?? content.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet help()}
  <p class="intro">{content.help}</p>
{/snippet}

<PageShell title={content.title} summary={content.summary} {nav} helpLabel={content.how} {help} width="reading">

  {#if view.kind === "loading"}
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, onretry)}
  {:else}
    {@const stats = view.stats}
    <Card title={content.about.title} emphasis="raised">
      <dl class="facts">
        <div class="fact">
          <dt class="note">{content.about.build}</dt>
          <dd class="figure"><code class="code">{stats.build}</code></dd>
        </div>
        <div class="fact">
          <dt class="note">{content.about.channel}</dt>
          <dd class="figure">{content.about.channels[stats.channel] ?? stats.channel}</dd>
        </div>
      </dl>
    </Card>

    <Card title={content.devStats.title}>
      {#snippet actions()}
        <Button
          tone={stats.on ? "neutral" : "accent"}
          busy={view.switching}
          aria-pressed={stats.on}
          onclick={() => ontoggle?.(!stats.on)}
        >
          {stats.on ? content.devStats.switchOff : content.devStats.switchOn(stats.hours)}
        </Button>
      {/snippet}
      <p class="body">
        {#if stats.on && stats.until}
          {stats.by_staff ? content.devStats.bySupport(content.time(stats.until)) : content.devStats.on(content.time(stats.until))}
        {:else}
          {content.devStats.off(stats.hours)}
        {/if}
      </p>
    </Card>

    <section class="part" aria-label={content.calls.title}>
      <h2 class="subtitle">{content.calls.title}</h2>
      {#if view.tokens.recent.length === 0}
        <p class="note">{content.calls.none}</p>
      {:else}
        <Table
          caption={content.calls.caption}
          columns={[
            { key: "at", label: content.calls.columns.at },
            { key: "tool", label: content.calls.columns.tool },
            { key: "id", label: content.calls.columns.id },
            { key: "took", label: content.calls.columns.took, align: "end" },
            { key: "hops", label: content.calls.columns.hops },
            { key: "tokens", label: content.calls.columns.tokens, align: "end" },
          ]}
          rows={view.tokens.recent}
          rowKey={(call) => String(call.seq)}
          density="compact"
        >
          {#snippet cell(call, key)}
            {#if key === "at"}{content.time(call.at)}
            {:else if key === "tool"}
              <code class="code">{call.tool}</code>{#if call.failed}&nbsp;<Badge tone="danger">{content.calls.failed}</Badge>{/if}
            {:else if key === "id"}{#if call.request_id}<code class="code">{call.request_id}</code>{/if}
            {:else if key === "took"}{@const micros = took(call.hops)}{micros === undefined ? "" : ms(micros)}
            {:else if key === "hops"}<span class="note">{hopsText(call.hops)}</span>
            {:else}{content.number(tokensOf(call.cost))}{/if}
          {/snippet}
        </Table>
      {/if}
    </section>

    {@const newest = view.tokens.recent.find((call) => call.hops.length > 0)}
    <Card title={content.waterfall.title}>
      {#if newest}
        {@const steps = hopSteps(newest.hops)}
        <Waterfall
          label={content.waterfall.label(newest.tool, newest.request_id ?? String(newest.seq))}
          {steps}
          total={steps[0]?.duration}
          words={content.waterfall.words}
          density="compact"
        />
      {:else}
        <p class="note">{content.waterfall.none}</p>
      {/if}
    </Card>

    <Card title={content.export.title}>
      {#snippet actions()}
        <Button tone="accent" busy={view.exported?.kind === "making"} onclick={onexport}>{content.export.make}</Button>
      {/snippet}
      <p class="body">{content.export.intro}</p>
      {#if view.exported?.kind === "making"}
        <p class="note" role="status">{content.export.making}</p>
      {:else if view.exported?.kind === "refused"}
        {@render refusal(view.exported.error, onexport)}
      {:else if view.exported?.kind === "made"}
        {@const made = view.exported.made}
        <p class="body" role="status">{content.export.made(made.name, content.bytes(made.bytes), made.redacted)}</p>
        {#if made.dropped_lines > 0}<p class="note">{content.export.dropped(made.dropped_lines)}</p>{/if}
        <div class="row">
          <Button onclick={() => onsave?.(made)}>{content.export.save}</Button>
          {#if view.exported.canShare}<Button onclick={() => onshare?.(made)}>{content.export.share}</Button>{/if}
        </div>
      {/if}
    </Card>
  {/if}
</PageShell>

<style>
  .subtitle {
    margin: 0;
    font: var(--cl-type-title);
  }

  .intro {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .body {
    margin: 0;
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .part {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(16ch, 1fr));
    gap: var(--cl-space-s);
    margin: 0;
  }

  .fact {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .figure {
    margin: 0;
    font: var(--cl-type-title);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
  }

  .code {
    font: var(--cl-type-code);
  }
</style>
