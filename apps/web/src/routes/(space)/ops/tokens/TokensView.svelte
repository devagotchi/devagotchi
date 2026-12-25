<!-- TokensView: what a person's AI calls cost in tokens, in each state the screen can be in. -->
<script lang="ts">
  import type { ApiError } from "../../../../api/call.ts";
  import type { CallDetail, Cost, ToolListsAnswer, TokensAnswer } from "../../../../api/generated/ops.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Meter from "#coldlight/primitives/Meter/Meter.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import { content } from "./content.ts";
  import { hopWords, ms, took } from "../hops.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";

  export type CallState =
    | { kind: "loading"; seq: number }
    | { kind: "shown"; detail: CallDetail }
    | { kind: "refused"; seq: number; error: ApiError };

  export type TokensState =
    | { kind: "loading" }
    | { kind: "refused"; error: ApiError }
    | { kind: "shown"; tokens: TokensAnswer; lists: ToolListsAnswer; reloading?: boolean; call?: CallState };

  interface Props {
    /** The domain's pages, as tabs. */
    nav?: PageNav;
    view: TokensState;
    /** Sums the calls again over another of the windows the hub offers. */
    onwindow?: (hours: number) => void;
    /** Opens one call's detail. */
    onopen?: (seq: number) => void;
    /** Closes the call's detail. */
    onclose?: () => void;
    /** Reads it all again. */
    onretry?: () => void;
    /** Goes to a page of the hub's a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, nav, onwindow, onopen, onclose, onretry, onnext }: Props = $props();

  const tokensOf = (cost: Cost) => cost.text_tokens + cost.visual_tokens;

  /** A `next` that is one of the hub's pages, rather than words to read. */
  const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");
</script>

{#snippet refusal(error: ApiError, fallback: string, retry?: () => void)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? fallback} live>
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

{#snippet stat(label: string, value: string)}
  <div class="stat">
    <dt class="note">{label}</dt>
    <dd class="figure">{value}</dd>
  </div>
{/snippet}

{#snippet help()}
  <p class="intro">{content.help}</p>
{/snippet}

<PageShell title={content.title} summary={content.lead} {nav} helpLabel={content.how} {help} width="reading">

  {#if view.kind === "loading"}
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, content.refusedTitle, onretry)}
  {:else}
    {@const tokens = view.tokens}
    {@const all = tokensOf(tokens.total)}
    <div class="controls">
      <Select
        label={content.window.label}
        hint={content.window.hint}
        width="fit"
        options={tokens.windows.map((hours) => ({ value: String(hours), label: content.window.option(hours) }))}
        value={String(tokens.hours)}
        disabled={view.reloading}
        onchange={(event) => onwindow?.(Number(event.currentTarget.value))}
      />
      {#if view.reloading}<p class="note" role="status">{content.reloading}</p>{/if}
    </div>

    <Card title={content.summary.title} emphasis="raised">
      <dl class="stats">
        {@render stat(content.summary.calls, `${content.number(tokens.calls)}${tokens.failed > 0 ? ` (${content.failed(tokens.failed)})` : ""}`)}
        {@render stat(content.summary.text, content.number(tokens.total.text_tokens))}
        {@render stat(content.summary.visual, content.number(tokens.total.visual_tokens))}
        {@render stat(content.summary.bytes, content.bytes(tokens.total.answer_bytes))}
      </dl>
      <Meter
        label={content.summary.split}
        value={tokens.total.text_tokens}
        max={all}
        valueText={content.summary.textShare(tokens.total.text_tokens, all)}
      />
      <p class="note">{content.summary.kept(tokens.kept)}</p>
    </Card>

    {#if tokens.calls === 0}
      <Notice tone="info" title={content.empty.title}>
        {content.empty.body}
        {#snippet next()}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own connect page -->
          <a class="link" href={content.paths.connect}>{content.empty.next}</a>
        {/snippet}
      </Notice>
    {:else}
      <section class="part" aria-label={content.tools.title}>
        <h2 class="subtitle">{content.tools.title}</h2>
        <Table
          caption={content.tools.caption}
          columns={[
            { key: "tool", label: content.tools.columns.tool },
            { key: "calls", label: content.tools.columns.calls, align: "end" },
            { key: "share", label: content.tools.columns.share },
            { key: "text", label: content.tools.columns.text, align: "end" },
            { key: "visual", label: content.tools.columns.visual, align: "end" },
            { key: "bytes", label: content.tools.columns.bytes, align: "end" },
          ]}
          rows={tokens.tools}
          rowKey={(tool) => tool.tool}
          density="compact"
        >
          {#snippet cell(tool, key)}
            {#if key === "tool"}<code class="code">{tool.tool}</code>
            {:else if key === "calls"}
              {content.number(tool.calls)}{#if tool.failed > 0}&nbsp;<Badge tone="danger">{content.failed(tool.failed)}</Badge>{/if}
            {:else if key === "share"}
              <Meter label={tool.tool} value={tokensOf(tool.cost)} max={all} valueText={content.tokens(tokensOf(tool.cost))} />
            {:else if key === "text"}{content.number(tool.cost.text_tokens)}
            {:else if key === "visual"}{content.number(tool.cost.visual_tokens)}
            {:else}{content.bytes(tool.cost.answer_bytes)}{/if}
          {/snippet}
        </Table>
      </section>

      <section class="part" aria-label={content.sessions.title}>
        <h2 class="subtitle">{content.sessions.title}</h2>
        <Table
          caption={content.sessions.caption}
          columns={[
            { key: "session", label: content.sessions.columns.session },
            { key: "client", label: content.sessions.columns.client },
            { key: "calls", label: content.sessions.columns.calls, align: "end" },
            { key: "tokens", label: content.sessions.columns.tokens, align: "end" },
            { key: "last", label: content.sessions.columns.last },
          ]}
          rows={tokens.sessions}
          rowKey={(session) => session.session ?? ""}
          density="compact"
        >
          {#snippet cell(session, key)}
            {#if key === "session"}
              {#if session.session}<code class="code">{session.session}</code>{:else}{content.sessions.none}{/if}
            {:else if key === "client"}{session.client ?? content.sessions.unknownClient}
            {:else if key === "calls"}{content.number(session.calls)}
            {:else if key === "tokens"}{content.number(tokensOf(session.cost))}
            {:else}{content.time(session.last_at)}{/if}
          {/snippet}
        </Table>
      </section>
    {/if}

    <section class="part" aria-label={content.lists.title}>
      <h2 class="subtitle">{content.lists.title}</h2>
      <p class="note">{content.lists.intro}</p>
      <Table
        caption={content.lists.caption}
        columns={[
          { key: "surface", label: content.lists.columns.surface },
          { key: "tools", label: content.lists.columns.tools, align: "end" },
          { key: "list", label: content.lists.columns.list, align: "end" },
          { key: "instructions", label: content.lists.columns.instructions, align: "end" },
          { key: "tokens", label: content.lists.columns.tokens, align: "end" },
        ]}
        rows={view.lists.surfaces}
        rowKey={(surface) => surface.surface}
        density="compact"
      >
        {#snippet cell(surface, key)}
          {#if key === "surface"}{content.surfaces[surface.surface]}
          {:else if key === "tools"}{content.number(surface.tools)}
          {:else if key === "list"}{content.bytes(surface.tools_bytes)}
          {:else if key === "instructions"}{content.bytes(surface.instructions_bytes)}
          {:else}{content.number(surface.text_tokens)}{/if}
        {/snippet}
      </Table>
    </section>

    {#if tokens.recent.length > 0}
      <section class="part" aria-label={content.recent.title}>
        <h2 class="subtitle">{content.recent.title}</h2>
        <Table
          caption={content.recent.caption}
          columns={[
            { key: "at", label: content.recent.columns.at },
            { key: "tool", label: content.recent.columns.tool },
            { key: "tokens", label: content.recent.columns.tokens, align: "end" },
            { key: "took", label: content.recent.columns.took, align: "end" },
            { key: "bytes", label: content.recent.columns.bytes, align: "end" },
            { key: "detail", label: content.recent.columns.detail },
          ]}
          rows={tokens.recent}
          rowKey={(call) => String(call.seq)}
          density="compact"
        >
          {#snippet cell(call, key)}
            {#if key === "at"}{content.time(call.at)}
            {:else if key === "tool"}
              <code class="code">{call.tool}</code>{#if call.failed}&nbsp;<Badge tone="danger">{content.recent.failed}</Badge>{/if}
            {:else if key === "tokens"}{content.number(tokensOf(call.cost))}
            {:else if key === "took"}{@const micros = took(call.hops)}{micros === undefined ? content.duration(call.cost.duration_ms) : ms(micros)}
            {:else if key === "bytes"}{content.bytes(call.cost.answer_bytes)}
            {:else}
              <Button
                emphasis="quiet"
                aria-label={content.recent.openLabel(call.tool, content.time(call.at))}
                busy={view.call?.kind === "loading" && view.call.seq === call.seq}
                onclick={() => onopen?.(call.seq)}
              >
                {content.recent.open}
              </Button>
            {/if}
          {/snippet}
        </Table>
      </section>
    {/if}

    {#if view.call?.kind === "loading"}
      <p class="note" role="status">{content.call.loading}</p>
    {:else if view.call?.kind === "refused"}
      {@render refusal(view.call.error, content.refusedTitle, onclose)}
    {:else if view.call?.kind === "shown"}
      {@const detail = view.call.detail}
      <Card title={content.call.title(detail.tool)} emphasis="raised">
        {#snippet actions()}
          <Button emphasis="quiet" onclick={onclose}>{content.call.close}</Button>
        {/snippet}
        {#if detail.failed}<Badge tone="danger">{content.call.failed}</Badge>{/if}
        <dl class="stats">
          {@render stat(content.call.facts.at, content.time(detail.at))}
          {@render stat(content.call.facts.session, detail.session ?? content.sessions.none)}
          {@render stat(content.call.facts.client, detail.client ?? content.sessions.unknownClient)}
          {@render stat(content.call.facts.duration, content.duration(detail.cost.duration_ms))}
          {@render stat(content.call.facts.argumentsSize, content.bytes(detail.cost.argument_bytes))}
          {@render stat(content.call.facts.answer, content.bytes(detail.cost.answer_bytes))}
          {@render stat(content.call.facts.text, content.number(detail.cost.text_tokens))}
          {@render stat(content.call.facts.visual, content.number(detail.cost.visual_tokens))}
        </dl>
        {#if detail.hops.length > 0}
          <h3 class="label">{content.call.hops}</h3>
          {#if detail.request_id}<p class="note">{content.call.requestId} <code class="code">{detail.request_id}</code></p>{/if}
          <Table
            caption={content.call.hopsCaption}
            columns={[
              { key: "name", label: content.call.hopColumns.name },
              { key: "what", label: content.call.hopColumns.what },
              { key: "ms", label: content.call.hopColumns.ms, align: "end" },
            ]}
            rows={detail.hops}
            rowKey={(hop) => hop.name}
            density="compact"
          >
            {#snippet cell(hop, key)}
              {#if key === "name"}<code class="code">{hop.name}</code>
              {:else if key === "what"}{hopWords[hop.name] ?? hop.name}
              {:else}{ms(hop.micros)}{/if}
            {/snippet}
          </Table>
        {/if}
        <h3 class="label">{content.call.arguments}</h3>
        {#if detail.arguments}<Code code={detail.arguments} display="block" />{:else}<p class="note">{content.call.none}</p>{/if}
        <h3 class="label">{content.call.output}</h3>
        {#if detail.output}<Code code={detail.output} display="block" />{:else}<p class="note">{content.call.none}</p>{/if}
        <p class="note">{content.call.cut}</p>
      </Card>
    {/if}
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

  .label {
    margin: 0;
    font: var(--cl-type-label);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--cl-space-s);
  }

  .part {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(16ch, 1fr));
    gap: var(--cl-space-s);
    margin: 0;
  }

  .stat {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .figure {
    margin: 0;
    font: var(--cl-type-title);
    font-variant-numeric: tabular-nums;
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
