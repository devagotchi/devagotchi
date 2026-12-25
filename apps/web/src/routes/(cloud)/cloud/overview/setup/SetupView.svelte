<!-- SetupView: Overview's Setup page, the service from its claim to customers starting for free, in order, as a checklist the engine reads (tenancy_service_get's `setup`: which steps, each one's state and how far it has come; setup.ts says only where each button goes): claimed, the domain (ready when the service has its own hosts and every one of them is right at its DNS provider; its names are added on the Domains page, ADR 0011), email, Google and GitHub sign-in, search engines, who gets in, plans and prices, payments (where the edition takes them), staff. Each step says whether it is ready, and a step still to do says what it is for; its button opens a guide (the exact steps, and the address or command to copy) or the page where it is done. -->
<script lang="ts">
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Meter from "#coldlight/primitives/Meter/Meter.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content } from "../../content.ts";
  import type { SetupStep } from "../../../../../api/generated/tenancy.ts";
  import { setupGo, type SetupGuide } from "../../setup.ts";
  import { isPage, type SetupState } from "../../state.ts";

  interface Props {
    view: SetupState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Goes to one of the hub's pages. */
    onnext?: (path: string) => void;
    /** Reads the service again. */
    onretry?: () => void;
  }

  let { view, nav, onnext, onretry }: Props = $props();

  const t = content.setup;
  const service = $derived(view.kind === "shown" ? view.service : undefined);

  let googleOpen = $state(false);
  let githubOpen = $state(false);
  let mailOpen = $state(false);
  let searchOpen = $state(false);

  const steps = $derived(service?.setup.steps ?? []);
  const progress = $derived(service?.setup ?? { done: 0, of: 0 });
  const guides: Record<SetupGuide, () => void> = {
    mail: () => (mailOpen = true),
    google: () => (googleOpen = true),
    github: () => (githubOpen = true),
    search: () => (searchOpen = true),
  };
  const open = (step: SetupStep) => {
    const go = setupGo[step.id];
    return "page" in go ? onnext?.(go.page) : guides[go.guide]();
  };
  const copy = { copyLabel: t.copy, copiedLabel: t.copied, copyFailedLabel: t.copyFailed };
</script>

{#snippet status()}
  {#if service}
    <Badge tone={progress.done === progress.of ? "success" : "warning"}>{t.progress(progress.done, progress.of)}</Badge>
  {/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status} helpLabel={content.how} {help} width="reading">
  {#if view.kind === "loading"}
    <p class="small" role="status">{content.overview.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={content.refusals[view.error.code]?.title ?? content.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        {#if isPage(view.error.next) && view.error.next !== "/"}
          <Button tone="accent" onclick={() => onnext?.(view.error.next as string)}>{content.goNext}</Button>
        {:else}
          <Button onclick={onretry}>{content.retry}</Button>
        {/if}
      {/snippet}
    </Notice>
  {:else if service}
    <Meter label={t.title} value={progress.done} max={Math.max(1, progress.of)} valueText={t.progress(progress.done, progress.of)} />
    <ol class="steps">
      {#each steps as step (step.id)}
        <li class="step" class:ready={step.state === "ready"} data-step={step.id}>
          <div class="words">
            <strong>{t.items[step.id].title}</strong>
            {#if step.state !== "ready"}<span class="small">{t.items[step.id].body}</span>{/if}
          </div>
          {#if step.state === "ready"}
            <Badge tone="success">{t.ready}</Badge>
          {:else if step.optional}
            <Badge tone="neutral">{t.optional}</Badge>
          {:else if step.state === "to_do"}
            <Badge tone="warning">{t.todo}</Badge>
          {/if}
          {#if service.can_change || step.state !== "ready"}
            <Button tone={step.state === "to_do" ? "accent" : "neutral"} emphasis={step.state === "to_do" ? "solid" : "outline"} onclick={() => open(step)}
              >{t.items[step.id].action}</Button
            >
          {/if}
        </li>
      {/each}
    </ol>
  {/if}
</PageShell>

{#if service}
<Dialog bind:open={googleOpen} title={t.google.title} description={t.google.description} closeLabel={t.close}>
  <ol class="guide">
    {#each t.google.steps as line, index (index)}
      <li>{line}</li>
    {/each}
  </ol>
  <p class="label">{t.google.redirect}</p>
  <Code code={service.google_callback} {...copy} />
  {#snippet actions()}
    <!-- Google's own console, outside this app: no route to resolve. -->
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
    <a class="external" href="https://console.cloud.google.com/apis/credentials" target="_blank" rel="noopener noreferrer">{t.google.consoleLink}</a>
    <Button tone="accent" onclick={() => onnext?.("/admin#sign-in")}>{t.google.settings}</Button>
  {/snippet}
</Dialog>

<Dialog bind:open={githubOpen} title={t.github.title} description={t.github.description} closeLabel={t.close}>
  <ol class="guide">
    {#each t.github.steps as line, index (index)}
      <li>{line}</li>
    {/each}
  </ol>
  <p class="label">{t.github.redirect}</p>
  <Code code={service.github_callback} {...copy} />
  {#snippet actions()}
    <!-- GitHub's own settings, outside this app: no route to resolve. -->
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
    <a class="external" href="https://github.com/settings/developers" target="_blank" rel="noopener noreferrer">{t.github.consoleLink}</a>
    <Button tone="accent" onclick={() => onnext?.("/admin#sign-in")}>{t.github.settings}</Button>
  {/snippet}
</Dialog>

<Dialog bind:open={searchOpen} title={t.search.title} description={t.search.description} closeLabel={t.close}>
  <ol class="guide">
    {#each t.search.steps as line, index (index)}
      <li>{line}</li>
    {/each}
  </ol>
  <p class="label">{t.search.sitemap}</p>
  <Code code={service.sitemap} {...copy} />
  <p class="small">{t.search.already}</p>
  {#snippet actions()}
    <!-- The search engines' own consoles, outside this app: no route to resolve. -->
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
    <a class="external" href="https://www.bing.com/webmasters" target="_blank" rel="noopener noreferrer">{t.search.bingLink}</a>
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
    <a class="external" href="https://search.google.com/search-console" target="_blank" rel="noopener noreferrer">{t.search.consoleLink}</a>
  {/snippet}
</Dialog>

<Dialog bind:open={mailOpen} title={t.mail.title} description={t.mail.description} closeLabel={t.close}>
  <ol class="guide">
    {#each t.mail.steps as line, index (index)}
      <li>{line}</li>
    {/each}
  </ol>
  {#snippet actions()}
    <Button emphasis="quiet" onclick={() => (mailOpen = false)}>{t.close}</Button>
    <Button tone="accent" onclick={() => onnext?.("/cloud/settings/email")}>{t.mail.settings}</Button>
  {/snippet}
</Dialog>
{/if}

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .steps {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .step {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    min-block-size: var(--cl-size-target);
    gap: var(--cl-space-s);
    align-items: center;
    padding: var(--cl-space-xs) var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-surface);
  }

  .step.ready {
    background: var(--cl-color-bg-soft);
  }

  .words {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .small {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .guide {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0 0 var(--cl-space-s);
    padding-inline-start: var(--cl-space-m);
  }

  .label {
    margin: 0 0 var(--cl-space-2xs);
    font: var(--cl-type-label);
  }

  .external {
    align-self: center;
    color: var(--cl-color-accent-fg);
  }
</style>
