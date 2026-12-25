<!-- ConnectView: how to connect each AI client to this hub, in each state the page can be in. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type { ConnectorsAnswer, Rendered, Surface } from "../../../api/generated/client-catalog.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Tabs from "#coldlight/primitives/Tabs/Tabs.svelte";
  import { content } from "./content.ts";

  export type ConnectState =
    | { kind: "loading" }
    | { kind: "failed"; error: ApiError }
    | { kind: "ready"; answer: ConnectorsAnswer };

  interface Props {
    view: ConnectState;
    onretry?: () => void;
  }

  let { view, onretry }: Props = $props();

  // The surfaces in the order the Rust enum lists them, each tab only when a client is on it.
  const ORDER = Object.keys(content.surfaces) as Surface[];
  const groups = $derived(
    view.kind === "ready"
      ? ORDER.map((surface) => ({
          surface,
          clients: view.answer.connectors.filter((client) => client.surface === surface),
        })).filter((group) => group.clients.length > 0)
      : [],
  );
  let selected = $state<string>(ORDER[0] ?? "cli");
  const copy = { copyLabel: content.copy, copiedLabel: content.copied, copyFailedLabel: content.copyFailed };
</script>

{#snippet client(item: Rendered)}
  <Card title={item.name} headingLevel={3}>
    {#snippet actions()}
      <Badge tone={item.proof === "ci" ? "success" : "neutral"}>{content.proof[item.proof]}</Badge>
    {/snippet}
    {#if item.plugin}
      <h4 class="label">{content.plugin}</h4>
      <Code code={item.plugin.steps.join("\n")} {...copy} />
    {/if}
    {#if item.command}
      <h4 class="label">{content.command}</h4>
      <Code code={item.command} {...copy} />
    {/if}
    {#if item.snippet}
      <h4 class="label">{content.snippet}</h4>
      <Code code={item.snippet} language={item.format ?? undefined} {...copy} />
    {/if}
    {#if item.steps.length > 0}
      <h4 class="label">{content.steps}</h4>
      <ol class="steps">
        {#each item.steps as step (step)}<li>{step}</li>{/each}
      </ol>
    {/if}
    {#if item.plan_limits}<p class="note">{item.plan_limits}</p>{/if}
    <p class="note">
      {content.checked(item.checked_on)}
      {#each item.docs as doc (doc)}
        ·
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a vendor's documentation URL, not one of this app's routes -->
        <a href={doc} rel="external noreferrer">{content.docs}</a>
      {/each}
    </p>
  </Card>
{/snippet}

<section class="connect">
  <h1 class="title">{content.title}</h1>
  <p class="intro">{content.intro}</p>

  {#if view.kind === "loading"}
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "failed"}
    <Notice tone="danger" title={content.failed} live>
      {view.error.message}{#if view.error.next}&nbsp;{view.error.next}{/if}
      {#snippet next()}
        {#if onretry}<Button onclick={onretry}>{content.retry}</Button>{/if}
      {/snippet}
    </Notice>
  {:else}
    <h2 class="label">{content.address}</h2>
    <Code code={view.answer.mcp_url} {...copy} />
    <Tabs
      label={content.clients}
      tabs={groups.map((group) => ({ id: group.surface, label: content.surfaces[group.surface] }))}
      bind:selected
    >
      {#snippet panel(id: string)}
        <div class="clients">
          {#each groups.find((group) => group.surface === id)?.clients ?? [] as item (item.id)}
            {@render client(item)}
          {/each}
        </div>
      {/snippet}
    </Tabs>
  {/if}
</section>

<style>
  .connect {
    display: grid;
    gap: var(--cl-space-s);
    max-inline-size: var(--cl-size-measure);
    margin-inline: auto;
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .title {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .intro {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .label {
    margin: 0;
    font: var(--cl-type-label);
  }

  .clients {
    display: grid;
    gap: var(--cl-space-s);
    padding-block-start: var(--cl-space-s);
  }

  .steps {
    margin: 0;
    padding-inline-start: var(--cl-space-m);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }
</style>
