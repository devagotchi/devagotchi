<!-- AddMachineView: adding one of the person's machines, from choosing its system to seeing it online, in each state the screen can be in. -->
<script lang="ts">
  import type { ApiError } from "../../../../api/call.ts";
  import type { MachineAdded, MachineReady } from "../../../../api/generated/machines.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import DidYouKnow from "#coldlight/blocks/DidYouKnow/DidYouKnow.svelte";
  import KnowledgeDrop from "#coldlight/blocks/KnowledgeDrop/KnowledgeDrop.svelte";
  import Term from "#coldlight/blocks/Term/Term.svelte";
  import { NO_KNOWLEDGE, type Knowledge } from "../../../../api/knowledge.ts";
  import { content, type System } from "./content.ts";

  /** The machine's line and code, and the system it is for. */
  export interface Adding {
    system: System;
    added: MachineAdded;
    /** Where the machine is, once the hub was first asked. */
    ready?: MachineReady;
  }

  export type AddState =
    | { kind: "choose"; adding?: boolean; error?: ApiError }
    | ({ kind: "waiting"; unreachable?: boolean } & Adding)
    | ({ kind: "online" } & Adding & { ready: MachineReady })
    | ({ kind: "timed_out" } & Adding)
    | { kind: "refused"; error: ApiError };

  interface Props {
    view: AddState;
    /** Adds the machine named `name`, for `system`. */
    onadd?: (name: string, system: System) => void;
    /** Starts again from choosing a system. */
    onrestart?: () => void;
    /** Goes to a page of the hub's a refusal named as its `next`. */
    onnext?: (path: string) => void;
    /** The hub's knowledge: the words, the explainer and the facts beside the screen. */
    knowledge?: Knowledge;
  }

  let { view, onadd, onrestart, onnext, knowledge = NO_KNOWLEDGE }: Props = $props();

  const terms = $derived(content.knowledge.terms.map((id) => knowledge.term(id)).filter((term) => term !== undefined));
  const why = $derived(knowledge.drop(content.knowledge.why));
  const facts = $derived(knowledge.facts(...content.knowledge.factDomains));
  /** A different fact each day, the same all day. */
  const day = Math.floor(Date.now() / 86_400_000);

  const id = $props.id();
  const SYSTEMS = Object.keys(content.systems) as System[];

  let system = $state<System | undefined>(undefined);
  let name = $state("");

  /** A `next` that is one of the hub's pages, rather than words to read. */
  const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");

  const lineFor = (adding: Adding) => (adding.system === "windows" ? adding.added.windows : adding.added.linux);

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (system && name.trim() !== "") onadd?.(name.trim(), system);
  }
</script>

{#snippet refusal(error: ApiError)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? content.refusedTitle} live>
    {error.message}{#if error.next && !isPage(error.next)}&nbsp;{error.next}{/if}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== content.paths.here}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>
          {content.refusals[error.code]?.action ?? content.goNext}
        </Button>
      {:else if onrestart}
        <Button onclick={onrestart}>{content.refusals[error.code]?.action ?? content.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet line(adding: Adding)}
  <Card title={content.run.title(adding.added.name)} headingLevel={2}>
    <p class="note">{content.run.where[adding.system]}</p>
    <Code code={lineFor(adding)} display="block" copyLabel={content.run.copy} copiedLabel={content.run.copied} copyFailedLabel={content.run.copyFailed} />
    <p class="note">{content.code.expires(content.time(adding.added.expires_at))}</p>
  </Card>
{/snippet}

{#snippet approve(adding: Adding)}
  <Card title={content.code.title} headingLevel={2}>
    {#if adding.added.approve}
      <p class="body">{content.code.body}</p>
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own approve page, from the engine's answer -->
      <a class="link" href={adding.added.approve} target="_blank" rel="noopener">{content.code.open}</a>
    {:else}
      <p class="body">{content.code.none}</p>
    {/if}
  </Card>
{/snippet}

<section class="add">
  <h1 class="title">{content.title}</h1>
  <p class="intro">{content.intro}</p>
  {#if terms.length > 0}
    <p class="note">
      {content.knowledge.words}
      {#each terms as term, i (term.word)}{#if i > 0},{/if} <Term word={term.word} text={term.text} placement="below" />{/each}
    </p>
  {/if}

  {#if view.kind === "choose"}
    {#if view.error}{@render refusal(view.error)}{/if}
    <form class="form" onsubmit={submit}>
      <fieldset class="group" aria-labelledby="{id}-systems">
        <p class="label" id="{id}-systems">{content.choose.systems}</p>
        <div class="systems">
          {#each SYSTEMS as each (each)}
            <label class="choice">
              <input type="radio" class="box" name="{id}-system" value={each} bind:group={system} />
              <span>{content.systems[each]}</span>
            </label>
          {/each}
        </div>
      </fieldset>
      <Field label={content.choose.name} hint={content.choose.nameHint} bind:value={name} autocomplete="off" required />
      <div class="actions">
        <Button type="submit" tone="accent" emphasis="solid" busy={view.adding} disabled={!system || name.trim() === ""}>
          {view.adding ? content.choose.adding : content.choose.submit}
        </Button>
        {#if why}<KnowledgeDrop title={why.title} text={why.text} refs={why.refs} closeLabel={content.knowledge.close} align="end" />{/if}
      </div>
    </form>
  {:else if view.kind === "refused"}
    {@render refusal(view.error)}
  {:else if view.kind === "waiting"}
    {@render line(view)}
    {#if !view.ready || view.ready.state === "not_enrolled"}{@render approve(view)}{/if}
    <Notice tone="info" title={content.states[view.ready?.state ?? "not_enrolled"]} live>
      {#if view.ready}{view.ready.message}{#if view.ready.next}&nbsp;{view.ready.next}{/if}{/if}
      {content.watching}
    </Notice>
    {#if view.unreachable}<p class="note" role="status">{content.unreachable}</p>{/if}
    <DidYouKnow heading={content.knowledge.factsHeading} {facts} start={day} sourceLabel={content.knowledge.source} nextLabel={content.knowledge.next} />
  {:else if view.kind === "online"}
    <Notice tone="success" title={content.states.online} live>
      {content.online.body(view.added.name)}
      {#snippet next()}
        <Button onclick={onrestart}>{content.online.next}</Button>
      {/snippet}
    </Notice>
  {:else}
    {@const revoked = view.ready?.state === "revoked"}
    <Notice tone="warning" title={revoked ? content.states.revoked : content.timedOut.title} live>
      {#if view.ready && revoked}{view.ready.message}{#if view.ready.next}&nbsp;{view.ready.next}{/if}{:else}{content.timedOut.body}{/if}
      {#snippet next()}
        <Button tone="accent" onclick={onrestart}>{content.timedOut.retry}</Button>
      {/snippet}
    </Notice>
  {/if}
</section>

<style>
  .add {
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

  .intro,
  .body {
    margin: 0;
  }

  .intro {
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

  .form {
    display: grid;
    gap: var(--cl-space-s);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-s);
  }

  .group {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    border: 0;
  }

  .systems {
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
