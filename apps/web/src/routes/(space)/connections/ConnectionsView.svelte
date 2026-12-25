<!-- ConnectionsView: the outside services a person's agents and apps call through the hub, connecting one, removing one, and the guide for an app, in each state the screen can be in. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type { ConnectionAdd, ConnectionRow, ConnectionsAnswer } from "../../../api/generated/connections.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import AppGuide from "./AppGuide.svelte";
  import { content } from "./content.ts";

  export type ConnectionsState =
    | { kind: "loading" }
    | { kind: "refused"; error: ApiError }
    | {
        kind: "shown";
        list: ConnectionsAnswer;
        /** A service is being checked and connected. */
        adding?: boolean;
        /** The connection being removed. */
        removing?: string;
        /** What the last change recorded (ui.md U11). */
        recorded?: string;
        /** Why the last change was not made. */
        error?: ApiError;
      };

  interface Props {
    view: ConnectionsState;
    /** Connects a service: its key is checked by the hub before anything is kept. */
    onadd?: (input: ConnectionAdd) => void;
    /** Removes the connection `name`. */
    onremove?: (name: string) => void;
    /** Reads the connections again. */
    onretry?: () => void;
    /** Goes to a page of the hub's a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, onadd, onremove, onretry, onnext }: Props = $props();

  const id = $props.id();

  let service = $state<string | undefined>(undefined);
  let name = $state("");
  let key = $state("");
  let reference = $state("");
  let source = $state<"key" | "vaultix">("key");

  const offered = $derived(view.kind === "shown" ? view.list.services : []);
  const chosen = $derived(offered.find((each) => each.id === service) ?? offered[0]);

  /** A `next` that is one of the hub's pages, rather than words to read. */
  const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");

  /** The person chose a Vaultix reference, and this hub reads from one for them. */
  const fromVaultix = $derived(view.kind === "shown" && view.list.vaultix && source === "vaultix");
  const ready = $derived(fromVaultix ? reference.trim() !== "" : key.trim() !== "");

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!chosen || !ready) return;
    onadd?.(
      fromVaultix
        ? { service: chosen.id, name: name.trim(), key: "", reference: reference.trim() }
        : { service: chosen.id, name: name.trim(), key: key.trim(), reference: "" },
    );
  }

  // A change that was made empties the form, so the key does not stay on the screen.
  $effect(() => {
    if (view.kind === "shown" && view.recorded) {
      key = "";
      name = "";
      reference = "";
    }
  });
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? title} live>
    {error.message}{#if error.next && !isPage(error.next)}&nbsp;{error.next}{/if}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== content.paths.here}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>
          {content.refusals[error.code]?.action ?? content.goNext}
        </Button>
      {:else if onretry}
        <Button onclick={onretry}>{content.refusals[error.code]?.action ?? content.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet row(connection: ConnectionRow, removing: boolean)}
  <div class="row">
    <div class="what">
      <p class="name"><strong>{connection.name}</strong> <Badge>{connection.title}</Badge></p>
      <p class="note">
        {connection.reference ? content.connected.vaultix(connection.reference) : content.connected.key(connection.hint)} ·
        {content.connected.added(content.time(connection.created_at))} ·
        {connection.last_used_at ? content.connected.used(content.time(connection.last_used_at)) : content.connected.never}
      </p>
    </div>
    <Button
      tone="danger"
      emphasis="quiet"
      aria-label={removing ? content.connected.removingLabel(connection.name) : content.connected.removeLabel(connection.name)}
      busy={removing}
      onclick={() => onremove?.(connection.name)}
    >
      {removing ? content.connected.removing : content.connected.remove}
    </Button>
  </div>
{/snippet}

<section class="connections">
  <h1 class="title">{content.title}</h1>
  <p class="intro">{content.intro}</p>

  {#if view.kind === "loading"}
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, content.refusedTitle)}
  {:else}
    {#if view.error}
      {@render refusal(view.error, content.changeRefused)}
    {:else if view.recorded}
      <Notice tone="success" title={content.recorded} live>{view.recorded}</Notice>
    {/if}

    <Card title={content.connected.title} headingLevel={2}>
      <List items={view.list.connections} key={(connection) => connection.name} label={content.connected.label}>
        {#snippet item(connection)}{@render row(connection, view.kind === "shown" && view.removing === connection.name)}{/snippet}
        {#snippet empty()}
          <Notice tone="info" title={content.connected.empty.title}>{content.connected.empty.body}</Notice>
        {/snippet}
      </List>
    </Card>

    <Card title={content.add.title} headingLevel={2}>
      <form class="form" onsubmit={submit}>
        <Select label={content.add.service} options={offered.map((each) => ({ value: each.id, label: each.title }))} bind:value={service} required />
        {#if chosen}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the service's own key page, from the engine's catalog -->
          <a class="link" href={chosen.keys_at} target="_blank" rel="noreferrer">{content.add.keysAt(chosen.title)}</a>
        {/if}
        <Field label={content.add.name} hint={content.add.nameHint} bind:value={name} autocomplete="off" />
        {#if view.list.vaultix}
          <fieldset class="group" aria-labelledby="{id}-source">
            <p class="label" id="{id}-source">{content.add.source}</p>
            <div class="sources">
              {#each ["key", "vaultix"] as const as each (each)}
                <label class="choice">
                  <input type="radio" class="box" name="{id}-source" value={each} bind:group={source} />
                  <span>{content.add.sources[each]}</span>
                </label>
              {/each}
            </div>
          </fieldset>
        {/if}
        {#if fromVaultix}
          <Field label={content.add.reference} hint={content.add.referenceHint} bind:value={reference} autocomplete="off" required />
        {:else}
          <Field
            label={content.add.key}
            type="password"
            hint={chosen ? content.add.keyHint(chosen.key_hint) : undefined}
            bind:value={key}
            autocomplete="off"
            required
          />
        {/if}
        <div>
          <Button type="submit" tone="accent" emphasis="solid" busy={view.adding} disabled={!ready}>
            {view.adding ? content.add.adding : content.add.submit}
          </Button>
        </div>
      </form>
    </Card>

    <AppGuide callUrl={view.list.call_url} keysUrl={view.list.keys_url} />
  {/if}
</section>

<style>
  .connections {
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

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--cl-space-xs);
  }

  .what {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .name {
    margin: 0;
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
  }

  .label {
    margin: 0;
    font: var(--cl-type-label);
  }

  .group {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    border: 0;
  }

  .sources {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
  }

  .choice {
    display: inline-flex;
    align-items: center;
    gap: var(--cl-space-xs);
    min-block-size: var(--cl-size-target);
    cursor: pointer;
  }

  .box {
    inline-size: var(--cl-space-m);
    block-size: var(--cl-space-m);
    margin: 0;
    accent-color: var(--cl-color-accent-fill);
  }

  .link {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }
</style>
