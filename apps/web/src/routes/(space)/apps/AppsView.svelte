<!-- AppsView: the AI apps connected to a person's account, their switches and their sessions, in each state the screen can be in. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type { ConnectedApp, ConnectedApps, Scope } from "../../../api/generated/identity.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Tooltip from "#coldlight/primitives/Tooltip/Tooltip.svelte";
  import { content } from "./content.ts";

  export type AppsState =
    | { kind: "loading" }
    | { kind: "refused"; error: ApiError }
    | {
        kind: "shown";
        apps: ConnectedApps;
        /** The app a change is being saved for. */
        saving?: string;
        /** What the last change recorded (ui.md U11). */
        recorded?: string;
        /** Why the last change was not made. */
        error?: ApiError;
      };

  interface Props {
    view: AppsState;
    /** Sets an app's switches to exactly `scopes`. */
    onswitch?: (id: string, scopes: Scope[]) => void;
    /** Ends an app's session now. */
    onend?: (id: string) => void;
    /** Reads the apps again. */
    onretry?: () => void;
    /** Goes to a page of the hub's a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, onswitch, onend, onretry, onnext }: Props = $props();

  /** A `next` that is one of the hub's pages, rather than words to read. */
  const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");

  function toggle(app: ConnectedApp, scope: Scope, on: boolean) {
    const scopes = app.switches.filter((each) => (each.id === scope ? on : each.on)).map((each) => each.id);
    onswitch?.(app.id, scopes);
  }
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

<section class="apps">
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

    {#if view.apps.apps.length === 0}
      <Notice tone="info" title={content.empty.title}>
        {content.empty.body}
        {#snippet next()}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own connect page -->
          <a class="link" href={content.paths.connect}>{content.empty.next}</a>
        {/snippet}
      </Notice>
    {:else}
      {#each view.apps.apps as app (app.id)}
        {@const saving = view.saving === app.id}
        <Card title={app.name} headingLevel={2}>
          {#snippet actions()}
            <Button tone="danger" emphasis="outline" aria-label={content.endLabel(app.name)} disabled={saving} onclick={() => onend?.(app.id)}>
              {content.end}
            </Button>
          {/snippet}
          <p class="note">{content.active(content.time(app.active_at))}</p>
          <p class="note">{app.session_ends_at ? content.ends(content.time(app.session_ends_at)) : content.noEnd}</p>
          <fieldset class="group" aria-label={content.switches(app.name)} aria-busy={saving || undefined}>
            {#each app.switches as each (each.id)}
              <Tooltip text={each.tip}>
                {#snippet children(described)}
                  <label class="choice">
                    <input
                      type="checkbox"
                      class="box"
                      checked={each.on}
                      disabled={saving}
                      onchange={(event) => toggle(app, each.id, event.currentTarget.checked)}
                      {...described}
                    />
                    <span>{each.label}</span>
                  </label>
                {/snippet}
              </Tooltip>
            {/each}
          </fieldset>
          {#if saving}<p class="note" role="status">{content.saving}</p>{/if}
        </Card>
      {/each}
    {/if}
  {/if}
</section>

<style>
  .apps {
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

  .group {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    border: 0;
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
