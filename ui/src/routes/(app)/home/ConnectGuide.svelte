<!-- ConnectGuide: connecting an AI to this hub, guided. First every AI the hub's catalog knows, grouped by where it runs (desktop apps, terminal, editor, browser); then the chosen one's own steps, with the hub's address, the command or config to copy, and where the config lives on each system. Every word of the steps is the catalog's (connectors_list). -->
<script lang="ts">
  import type { Rendered } from "../../../api/generated/client-catalog.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import { content } from "./content.ts";
  import type { CatalogState } from "./state.ts";

  interface Props {
    open: boolean;
    catalog: CatalogState;
    /** Reads the catalog again after a refusal. */
    onretry?: () => void;
    onclose?: () => void;
  }

  let { open = $bindable(), catalog, onretry, onclose }: Props = $props();

  const t = content.guide;
  // The order the groups are shown in: the apps most people use first.
  const surfaces = ["desktop", "web", "cli", "ide", "agent-framework", "api"] as const;

  let chosen = $state<Rendered | undefined>();

  const groups = $derived(
    catalog.kind === "shown"
      ? surfaces
          .map((surface) => ({ surface, clients: catalog.catalog.connectors.filter((client) => client.surface === surface) }))
          .filter((group) => group.clients.length > 0)
      : [],
  );

  const copy = { copyLabel: t.copy, copiedLabel: t.copied, copyFailedLabel: t.copyFailed };

  function close() {
    chosen = undefined;
    onclose?.();
  }
</script>

<Dialog bind:open title={chosen ? chosen.name : t.title} description={chosen ? undefined : t.description} closeLabel={t.close} onclose={close}>
  {#if catalog.kind === "loading" || catalog.kind === "closed"}
    <p class="muted" role="status">{t.loading}</p>
  {:else if catalog.kind === "refused"}
    <Notice tone="danger" title={content.refusedTitle} live>
      {catalog.error.message}
      {#snippet next()}
        <Button onclick={onretry}>{content.retry}</Button>
      {/snippet}
    </Notice>
  {:else if !chosen}
    <div class="address">
      <span class="label">{t.address}</span>
      <Code code={catalog.catalog.mcp_url} display="inline" {...copy} />
    </div>
    {#each groups as group (group.surface)}
      <section class="group" aria-label={t.surfaces[group.surface] ?? group.surface}>
        <h3 class="heading">{t.surfaces[group.surface] ?? group.surface}</h3>
        <ul class="clients">
          {#each group.clients as client (client.id)}
            <li>
              <button type="button" class="client" data-client={client.id} onclick={() => (chosen = client)}>
                <span class="initial" aria-hidden="true">{client.name.slice(0, 1)}</span>
                <span class="name">{client.name}</span>
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  {:else}
    <div class="steps" data-client={chosen.id}>
      {#if chosen.command}
        <section>
          <h3 class="heading">{t.command}</h3>
          <Code code={chosen.command} language="bash" {...copy} />
        </section>
      {/if}
      {#if chosen.snippet}
        <section>
          <h3 class="heading">{t.snippet}</h3>
          {#if chosen.config_path}
            <ul class="paths">
              {#each Object.entries(chosen.config_path) as [os, path] (os)}
                {#if path}
                  <li>{t.configAt(t.os[os] ?? os, path)}</li>
                {/if}
              {/each}
            </ul>
          {/if}
          <Code code={chosen.snippet} language={chosen.format ?? undefined} {...copy} />
        </section>
      {/if}
      {#if chosen.steps.length > 0}
        <section>
          <h3 class="heading">{chosen.command || chosen.snippet ? t.steps : t.title}</h3>
          <ol class="numbered">
            {#each chosen.steps as step, index (index)}
              <li>{step}</li>
            {/each}
          </ol>
          {#if !chosen.command && !chosen.snippet}
            <div class="address">
              <span class="label">{t.address}</span>
              <Code code={catalog.catalog.mcp_url} display="inline" {...copy} />
            </div>
          {/if}
        </section>
      {/if}
      {#if chosen.plugin}
        <section>
          <h3 class="heading">{t.plugin}</h3>
          <ol class="numbered">
            {#each chosen.plugin.steps as step, index (index)}
              <li>{step}</li>
            {/each}
          </ol>
        </section>
      {/if}
      {#if chosen.plan_limits}
        <p class="muted">{chosen.plan_limits}</p>
      {/if}
    </div>
  {/if}
  {#snippet actions()}
    {#if chosen}
      <Button emphasis="quiet" onclick={() => (chosen = undefined)}>{t.back}</Button>
    {/if}
    <Button tone="accent" onclick={() => (open = false)}>{t.close}</Button>
  {/snippet}
</Dialog>

<style>
  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .address {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
    margin-block: var(--cl-space-xs);
  }

  .label {
    font: var(--cl-type-label);
  }

  .group {
    margin-block-start: var(--cl-space-s);
  }

  .heading {
    margin: 0 0 var(--cl-space-2xs);
    font: var(--cl-type-label);
    color: var(--cl-color-fg-muted);
  }

  .clients {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(22ch, 1fr));
    gap: var(--cl-space-2xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .client {
    display: flex;
    gap: var(--cl-space-xs);
    align-items: center;
    inline-size: 100%;
    min-block-size: var(--cl-size-target);
    padding: var(--cl-space-xs);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    font: var(--cl-type-body);
    text-align: start;
    cursor: pointer;
    transition:
      border-color var(--cl-duration-fast) var(--cl-easing-standard),
      background var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .client:hover {
    border-color: var(--cl-color-accent-fg);
    background: var(--cl-color-accent-subtle);
  }

  .client:focus-visible {
    outline: var(--cl-focus-width) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-focus-offset);
  }

  .initial {
    display: grid;
    place-items: center;
    flex: none;
    inline-size: var(--cl-space-l);
    block-size: var(--cl-space-l);
    border-radius: var(--cl-radius-s);
    background: var(--cl-color-accent-subtle);
    color: var(--cl-color-accent-fg);
    font-weight: var(--cl-weight-bold);
  }

  .steps {
    display: grid;
    gap: var(--cl-space-s);
  }

  .numbered {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding-inline-start: var(--cl-space-m);
  }

  .paths {
    margin: 0 0 var(--cl-space-2xs);
    padding-inline-start: var(--cl-space-m);
    font: var(--cl-type-small);
    font-family: var(--cl-font-mono);
  }

  @media (prefers-reduced-motion: reduce) {
    .client {
      transition: none;
    }
  }
</style>
