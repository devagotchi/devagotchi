<!-- SetupView: Overview's Setup page, the service from its claim to customers starting for free, in order, as a checklist read from the engine (tenancy_service_get, and dns_get for the domain; the steps are setup.ts's): claimed, the domain (ready when the service has its own hosts and every one of them is right at its DNS provider), email, Google and GitHub sign-in, search engines, who gets in, plans and prices, payments (where the edition has Billing), staff. Each step says whether it is ready, and a step still to do says what it is for; its button opens a guide (the exact steps, and the address or command to copy) or the page where it is done. -->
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
  import { setupProgress, setupSteps, type SetupGuide, type SetupStep } from "../../setup.ts";
  import { isPage, type SetupState } from "../../state.ts";

  interface Props {
    view: SetupState;
    /** Whether this edition has Billing, for the payments step. */
    billing?: boolean;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Goes to one of the hub's pages. */
    onnext?: (path: string) => void;
    /** Reads the service again. */
    onretry?: () => void;
  }

  let { view, billing = false, nav, onnext, onretry }: Props = $props();

  const t = content.setup;
  const service = $derived(view.kind === "shown" ? view.service : undefined);

  let googleOpen = $state(false);
  let githubOpen = $state(false);
  let mailOpen = $state(false);
  let domainOpen = $state(false);
  let searchOpen = $state(false);

  /** The installer's command for this server: its app's name, and the domain it is a name of. */
  const command = $derived.by(() => {
    if (!service) return "";
    const app = new URL(service.public_url).hostname;
    const domain = app.startsWith("app.") ? app.slice("app.".length) : app;
    return `sudo ./install.sh --domain ${app} --hosts ${domain}`;
  });

  const steps = $derived(view.kind === "shown" ? setupSteps(view.service, view.dns, billing) : []);
  const progress = $derived(setupProgress(steps));
  const guides: Record<SetupGuide, () => void> = {
    domain: () => (domainOpen = true),
    mail: () => (mailOpen = true),
    google: () => (googleOpen = true),
    github: () => (githubOpen = true),
    search: () => (searchOpen = true),
  };
  const open = (step: SetupStep) => ("page" in step.go ? onnext?.(step.go.page) : guides[step.go.guide]());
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
        <li class="step" class:ready={step.ready === true} data-step={step.id}>
          <div class="words">
            <strong>{t.items[step.id].title}</strong>
            {#if step.ready !== true}<span class="small">{t.items[step.id].body}</span>{/if}
          </div>
          {#if step.ready === true}
            <Badge tone="success">{t.ready}</Badge>
          {:else if step.optional}
            <Badge tone="neutral">{t.optional}</Badge>
          {:else if step.ready === false}
            <Badge tone="warning">{t.todo}</Badge>
          {/if}
          {#if service.can_change || step.ready !== true}
            <Button tone={step.ready === false ? "accent" : "neutral"} emphasis={step.ready === false ? "solid" : "outline"} onclick={() => open(step)}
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

<Dialog bind:open={domainOpen} title={t.domain.title} description={t.domain.description} closeLabel={t.close}>
  <ol class="guide">
    {#each t.domain.steps as line, index (index)}
      <li>{line}</li>
    {/each}
  </ol>
  <p class="label">{t.domain.command}</p>
  <Code code={command} {...copy} />
  {#snippet actions()}
    <Button emphasis="quiet" onclick={() => (domainOpen = false)}>{t.close}</Button>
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
    <Button tone="accent" onclick={() => onnext?.("/admin#mail")}>{t.mail.settings}</Button>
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
