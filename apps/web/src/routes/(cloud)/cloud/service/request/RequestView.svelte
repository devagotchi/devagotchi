<!-- RequestView: Cloud Admin's Service › A request (observe_request_get): find a request by its id, then what it was and why it was kept, every step it took on one time line (Waterfall: the request, its AI tool call, each query, each outside call, a machine's hops) and the lines it logged, in order. -->
<script lang="ts">
  import type { LineView, RequestAnswer, SpanView } from "../../../../../api/generated/observe.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Waterfall from "#coldlight/primitives/Waterfall/Waterfall.svelte";
  import { formatMs, type WaterfallStep } from "#coldlight/primitives/Waterfall/Waterfall.variants.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import type { RequestState } from "./state.ts";

  interface Props {
    view: RequestState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Opens the request `id` names. */
    onopen?: (id: string) => void;
  }

  let { view, nav, onopen }: Props = $props();

  // What is typed in the search, starting from the request shown or asked for.
  let typed = $derived(view.kind === "loading" || view.kind === "refused" ? view.id : view.kind === "shown" ? view.answer.request_id : "");

  type Tone = "neutral" | "accent" | "success" | "warning" | "pending" | "danger";
  const levelTone: Record<string, Tone> = { error: "danger", warn: "warning", info: "neutral", debug: "pending", trace: "pending" };

  // A span's fields its name does not already say, in words: its status, its outcome, its code.
  const said: Record<string, string> = { "http.response.status_code": "status", outcome: "outcome", "error.code": "code" };
  const detail = (span: SpanView) =>
    span.fields
      .filter((field) => said[field.name] !== undefined)
      .map((field) => `${said[field.name]} ${field.value}`)
      .join(" · ");

  function steps(answer: RequestAnswer): WaterfallStep[] {
    return answer.spans.map((span, index) => ({
      id: String(index),
      name: span.name,
      start: span.start_ms ?? 0,
      duration: span.duration_ms ?? 0,
      depth: span.depth,
      kind: span.kind,
      detail: detail(span) || undefined,
      whole: span.whole,
    }));
  }

  const fields = (line: LineView) => line.fields.map((field) => `${field.name}=${field.value}`).join("  ");

  function find(event: SubmitEvent) {
    event.preventDefault();
    const id = typed.trim();
    if (id !== "") onopen?.(id);
  }
</script>

{#snippet help()}
  <p class="help">{t.help}</p>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} helpLabel={t.how} {help}>
  <form class="search" onsubmit={find}>
    <div class="query"><Field label={t.search.label} hint={t.search.hint} type="search" bind:value={typed} width="fill" /></div>
    <Button type="submit" tone="accent" busy={view.kind === "loading"}>{t.search.find}</Button>
  </form>

  {#if view.kind === "asking"}
    <Notice tone="info" title={t.ask.title}>
      {t.ask.body}
      {#snippet next()}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own errors page -->
        <a class="link" href={t.paths.errors}>{t.ask.errors}</a>
      {/snippet}
    </Notice>
  {:else if view.kind === "loading"}
    <p class="intro" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone={view.error.code === "not_available" || view.error.code === "request_not_kept" ? "info" : "danger"} title={t.refusals[view.error.code] ?? t.refusedTitle} live>{view.error.message}</Notice>
  {:else}
    {@const answer = view.answer}
    <Card emphasis="raised" title={t.summaryLine(answer.method, answer.route ?? t.noRoute, answer.status, formatMs(answer.duration_ms ?? 0))}>
      {#snippet actions()}
        <Badge tone={answer.status >= 500 ? "danger" : answer.status >= 400 ? "warning" : "success"}>{answer.status}</Badge>
      {/snippet}
      <dl class="facts">
        <div class="fact"><dt>{t.facts.when}</dt><dd>{t.time(answer.at)}</dd></div>
        <div class="fact"><dt>{t.facts.took}</dt><dd>{formatMs(answer.duration_ms ?? 0)}</dd></div>
        <div class="fact"><dt>{t.facts.kept}</dt><dd>{t.keptBecause[answer.kept] ?? answer.kept}</dd></div>
        <div class="fact"><dt>{t.facts.account}</dt><dd>{#if answer.account}<code class="code">{answer.account}</code>{:else}{t.noAccount}{/if}</dd></div>
        <div class="fact"><dt>{t.facts.steps}</dt><dd>{answer.spans.length}</dd></div>
      </dl>
    </Card>

    <section class="part" aria-labelledby="steps">
      <h2 class="subtitle" id="steps">{t.waterfall.title}</h2>
      <Card emphasis="raised">
        <Waterfall label={`${t.waterfall.title}: ${answer.request_id}`} steps={steps(answer)} total={answer.duration_ms ?? undefined} words={t.waterfall.words} />
      </Card>
    </section>

    <section class="part" aria-labelledby="lines">
      <h2 class="subtitle" id="lines">{t.lines.title}</h2>
      {#if answer.lines.length === 0}
        <p class="intro">{t.lines.none}</p>
      {:else}
        <ol class="lines">
          {#each answer.lines as line, index (index)}
            <li class="line">
              <span class="at">{t.lines.at(formatMs(line.at_ms ?? 0))}</span>
              <Badge tone={levelTone[line.level] ?? "neutral"}>{t.lines.levels[line.level] ?? line.level}</Badge>
              <span class="message">{line.message}</span>
              {#if line.fields.length > 0}<code class="fields">{fields(line)}</code>{/if}
            </li>
          {/each}
        </ol>
      {/if}
    </section>

    {#if answer.dropped > 0}<p class="note">{t.dropped(answer.dropped)}</p>{/if}
    <p class="note">{t.kept(answer.kept_hours)}</p>
  {/if}
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .intro {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .subtitle {
    margin: 0;
    font: var(--cl-type-title);
  }

  .part {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .search {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: end;
    max-inline-size: 80ch;
  }

  .query {
    flex: 1 1 32ch;
  }

  .link {
    color: var(--cl-color-accent-fg);
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(14ch, 100%), 1fr));
    gap: var(--cl-space-s);
    margin: 0;
  }

  .fact {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .fact dt {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .fact dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .code,
  .fields {
    font: var(--cl-type-code);
  }

  .lines {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
    align-items: baseline;
    padding-block: var(--cl-space-2xs);
    border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
    font: var(--cl-type-small);
  }

  .at {
    min-inline-size: 10ch;
    color: var(--cl-color-fg-muted);
    font-family: var(--cl-font-mono);
    font-variant-numeric: tabular-nums;
  }

  .message {
    color: var(--cl-color-fg-default);
  }

  .fields {
    flex-basis: 100%;
    color: var(--cl-color-fg-muted);
    overflow-wrap: anywhere;
  }
</style>
