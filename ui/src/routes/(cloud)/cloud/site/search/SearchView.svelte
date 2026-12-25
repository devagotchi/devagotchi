<!-- SearchView: Cloud Admin › Site › Search (site_search_get): the search engines' verification codes, each with where to get it, reviewed in the app's confirm step and saved (site_verification_set); the sitemap's pages as the hub lists them, with a link to sitemap.xml; the robots rules as served, with a link to robots.txt and what comes next; and each page's structured data, checked. Staff without content:manage read everything and change nothing. Draws only: the page asks the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { PageCheck, SiteSearchAnswer, SitemapLine, SiteVerificationSet } from "../../../../../api/generated/site.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import { changesOf, checkLines, codesOf, pageName, sentOf, type Codes, type SearchState } from "./state.ts";

  interface Props {
    view: SearchState;
    nav?: PageNav;
    /** Starts with these codes, not yet saved: for the stories. */
    start?: Codes;
    onsave?: (codes: SiteVerificationSet) => void;
    onretry?: () => void;
  }

  let { view, nav, start, onsave, onretry }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view : undefined);
  const canChange = $derived(shown?.answer.can_change ?? false);

  // The codes start again from each answer the engine gives (as kept after a save).
  let codes = $state<Codes>({ google: "", bing: "" });
  let seen: SiteSearchAnswer | undefined;
  $effect(() => {
    const answer = shown?.answer;
    if (answer && answer !== seen) {
      codes = seen === undefined && start ? { ...start } : codesOf(answer);
      seen = answer;
    }
  });
  const changes = $derived(shown ? changesOf(shown.answer, codes) : []);
  const { google, bing } = t.verification;
  const passed = $derived(shown?.answer.checks.filter((check) => check.passed).length ?? 0);

  let confirming = $state(false);
  let pending = $state<string[]>([]);

  function review(event: SubmitEvent) {
    event.preventDefault();
    if (!canChange || changes.length === 0 || shown?.saving) return;
    pending = changes;
    confirming = true;
  }

  function confirm() {
    confirming = false;
    onsave?.(sentOf($state.snapshot(codes) as Codes));
  }
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={t.refusals[error.code]?.title ?? title} live>
    {error.message}
    {#snippet next()}
      {#if onretry && error.code === "issuer_unavailable"}<Button onclick={onretry}>{t.retry}</Button>{/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet help()}
  {#each t.help as line (line)}<p class="help">{line}</p>{/each}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} helpLabel={t.how} {help}>
  {#snippet status()}
    {#if shown}<Badge tone={passed === shown.answer.checks.length ? "success" : "pending"}>{t.status(passed, shown.answer.checks.length)}</Badge>{/if}
  {/snippet}

  {#if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, t.refusedTitle)}
  {:else}
    {@const answer = view.answer}
    {#if view.error}
      {@render refusal(view.error, t.changeRefused)}
    {:else if view.saved}
      <Notice tone="success" title={t.verification.saved} live>{view.saved}</Notice>
    {/if}
    {#if !canChange}
      <Notice tone="info" title={t.viewOnly.title}>{t.viewOnly.body}</Notice>
    {/if}

    <Card title={t.verification.title} description={t.verification.about} headingLevel={2}>
      <form class="codes" onsubmit={review} novalidate>
        <div class="code">
          <Field label={google.label} hint={google.hint} bind:value={codes.google} autocomplete="off" spellcheck="false" disabled={!canChange || view.saving} />
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the search engine's own site -->
          <a href={google.href} target="_blank" rel="noopener">{google.link}</a>
        </div>
        <div class="code">
          <Field label={bing.label} hint={bing.hint} bind:value={codes.bing} autocomplete="off" spellcheck="false" disabled={!canChange || view.saving} />
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the search engine's own site -->
          <a href={bing.href} target="_blank" rel="noopener">{bing.link}</a>
        </div>
        {#if canChange}
          <div class="actions">
            <Button type="submit" tone="accent" emphasis="solid" disabled={changes.length === 0} busy={view.saving}>{t.verification.review}</Button>
            {#if changes.length === 0}<span class="note">{t.verification.nothingChanged}</span>{/if}
          </div>
        {/if}
      </form>
    </Card>

    <Card title={t.sitemap.title} description={t.sitemap.about} headingLevel={2}>
      <div class="links">
        <Badge>{t.sitemap.count(answer.sitemap.length)}</Badge>
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the site's own file, which the hub serves -->
        <a href={answer.sitemap_url} target="_blank" rel="noopener">{t.sitemap.open}</a>
      </div>
      <Table caption={t.sitemap.caption} captionHidden narrow="cards" columns={[{ key: "loc", label: t.sitemap.columns.loc, rowHeader: true }, { key: "lastmod", label: t.sitemap.columns.lastmod }]} rows={answer.sitemap} rowKey={(line: SitemapLine) => line.loc}>
        {#snippet cell(line: SitemapLine, key: string)}
          {#if key === "loc"}<span class="loc">{line.loc}</span>{:else}{line.lastmod ?? t.sitemap.unknown}{/if}
        {/snippet}
      </Table>
    </Card>

    <Card title={t.robots.title} description={t.robots.about} headingLevel={2}>
      <div class="links">
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the site's own file, which the hub serves -->
        <a href={answer.robots_url} target="_blank" rel="noopener">{t.robots.open}</a>
      </div>
      <Code code={answer.robots} language={t.robots.language} copyLabel={t.robots.copy} copiedLabel={t.robots.copied} copyFailedLabel={t.robots.copyFailed} />
      <p class="note">{t.robots.next}</p>
    </Card>

    <Card title={t.checks.title} description={t.checks.about} headingLevel={2}>
      <Table
        caption={t.checks.caption}
        captionHidden
        narrow="cards"
        columns={[{ key: "page", label: t.checks.columns.page, rowHeader: true }, { key: "result", label: t.checks.columns.result }, { key: "found", label: t.checks.columns.found }]}
        rows={answer.checks}
        rowKey={(check: PageCheck) => check.page}
      >
        {#snippet cell(check: PageCheck, key: string)}
          {#if key === "page"}
            <span class="page">{pageName(check.page)}</span>
          {:else if key === "result"}
            <Badge tone={check.passed ? "success" : "danger"}>{check.passed ? t.checks.passed : t.checks.attention}</Badge>
          {:else}
            {@const lines = checkLines(check)}
            {#if lines.length === 0}
              <span class="note">{t.checks.none}</span>
            {:else}
              <ul class="lines">
                {#each lines as line (line)}<li>{line}</li>{/each}
              </ul>
            {/if}
          {/if}
        {/snippet}
      </Table>
    </Card>
  {/if}
</PageShell>

<Dialog bind:open={confirming} title={t.confirm.title} description={t.confirm.description} closeLabel={t.confirm.close}>
  <ul class="lines" aria-label={t.confirm.label}>
    {#each pending as line (line)}<li>{line}</li>{/each}
  </ul>
  {#snippet actions()}
    <Button onclick={() => (confirming = false)}>{t.confirm.cancel}</Button>
    <Button tone="accent" emphasis="solid" onclick={confirm}>{t.confirm.confirm}</Button>
  {/snippet}
</Dialog>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .codes,
  .code {
    display: grid;
    gap: var(--cl-space-xs);
    min-inline-size: 0;
  }

  .codes {
    gap: var(--cl-space-s);
  }

  .links,
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
  }

  a {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }

  .loc {
    overflow-wrap: anywhere;
  }

  .page {
    font: var(--cl-type-label);
  }

  .lines {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding-inline-start: var(--cl-space-m);
  }
</style>
