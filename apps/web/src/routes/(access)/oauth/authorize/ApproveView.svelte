<!-- ApproveView: the approval screen an AI app sends its person to, in each state it can be in. Its form is posted by the browser itself, so the hub's answer (a redirect to the app) is followed where the person is. -->
<script lang="ts">
  import { flushSync } from "svelte";
  import type { ApiError } from "../../../../api/call.ts";
  import type { ConsentAnswer } from "../../../../api/generated/identity.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Popover from "#coldlight/primitives/Popover/Popover.svelte";
  import Tooltip from "#coldlight/primitives/Tooltip/Tooltip.svelte";
  import { content } from "./content.ts";

  export type ApproveState =
    | { kind: "loading" }
    | { kind: "refused"; error: ApiError }
    | { kind: "ready"; answer: ConsentAnswer; sending?: boolean };

  interface Props {
    view: ApproveState;
    /** The browser is posting the form: the screen says so until the hub answers. */
    onsending?: () => void;
    /** Reads the request again. */
    onretry?: () => void;
    /** Goes to a page of the hub's a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, onsending, onretry, onnext }: Props = $props();

  const id = $props.id();

  /** The pressed button's decision. It is posted from a hidden field, not from the button: the
   * screen disables its buttons while the browser posts, and the browser leaves a disabled
   * button out of the form, so the hub would hear no decision. No button pressed, no decision. */
  let decision = $state("");

  function submit(event: SubmitEvent) {
    const pressed = event.submitter instanceof HTMLButtonElement ? event.submitter.value : "";
    // In the field before the browser reads the form, whatever else this submit changes.
    flushSync(() => (decision = pressed));
    onsending?.();
  }

  /** A `next` that is one of the hub's pages. */
  const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");
  /** A `next` that is the app's own address, carrying the refusal back to it. */
  const isApp = (next: string | undefined): next is string =>
    next !== undefined && (next.startsWith("https://") || next.startsWith("http://"));
</script>

<section class="approve">
  {#if view.kind === "loading"}
    <h1 class="title">{content.title}</h1>
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    {@const error = view.error}
    <h1 class="title">{content.title}</h1>
    <Notice tone="danger" title={content.refusals[error.code]?.title ?? content.refusedTitle} live>
      {error.message}{#if error.next && !isPage(error.next) && !isApp(error.next)}&nbsp;{error.next}{/if}
      {#snippet next()}
        {#if isPage(error.next)}
          <Button tone="accent" onclick={() => onnext?.(error.next as string)}>
            {content.refusals[error.code]?.action ?? content.goNext}
          </Button>
        {:else if isApp(error.next)}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own registered address, carrying the refusal back to it -->
          <a class="link" href={error.next} rel="noreferrer">{content.backToApp}</a>
        {:else if onretry}
          <Button onclick={onretry}>{content.refusals[error.code]?.action ?? content.retry}</Button>
        {/if}
      {/snippet}
    </Notice>
  {:else}
    {@const answer = view.answer}
    {@const form = answer.form}
    <h1 class="title">{content.heading(answer.app)}</h1>
    <p class="intro">{content.intro(answer.app, answer.account ?? content.newAccount)}</p>
    <p class="note">{content.sendsBack(answer.origin)}</p>

    <form method="post" action={form.action} class="form" onsubmit={submit}>
      {#each form.hidden as field (field.name)}
        <input type="hidden" name={field.name} value={field.value} />
      {/each}
      <input type="hidden" name={form.decision} value={decision} />

      <Card title={content.switches.legend(answer.app)} headingLevel={2}>
        <p class="note" id="{id}-switches-hint">{content.switches.hint}</p>
        <fieldset class="group" aria-label={content.switches.legend(answer.app)} aria-describedby="{id}-switches-hint">
          {#each answer.scopes as scope (scope.id)}
            <Tooltip text={scope.tip}>
              {#snippet children(described)}
                <label class="choice">
                  <input type="checkbox" class="box" name={scope.field} value="on" checked={scope.on} {...described} />
                  <span>{scope.label}</span>
                </label>
              {/snippet}
            </Tooltip>
          {/each}
        </fieldset>
        <Popover label={content.never.label} title={content.never.title} closeLabel={content.never.close}>
          <List items={answer.never} key={(line) => line} label={content.never.title}>
            {#snippet item(line)}{line}{/snippet}
          </List>
        </Popover>
      </Card>

      <Card title={content.session.legend(answer.app)} headingLevel={2}>
        <fieldset class="group" aria-label={content.session.legend(answer.app)}>
          {#each answer.session_hours.offered as hours (hours)}
            <label class="choice">
              <input
                type="radio"
                class="box"
                name={answer.session_hours.field}
                value={String(hours)}
                checked={hours === answer.session_hours.default}
              />
              <span>{content.session.hours(hours)}</span>
            </label>
          {/each}
        </fieldset>
      </Card>

      {#if answer.account === null}
        <Notice tone="info" title={content.newAccount}>
          {content.newAccountNote}
          {#snippet next()}
            <span class="note">{content.haveAccount}</span>
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own sign-in page, which returns here -->
            <a class="link" href={answer.sign_in}>{content.signIn}</a>
          {/snippet}
        </Notice>
      {/if}

      <div class="actions">
        <Button type="submit" tone="accent" emphasis="solid" value={form.approve} busy={view.sending}>
          {view.sending ? content.sending : content.approve}
        </Button>
        <Button type="submit" value={form.deny} disabled={view.sending}>{content.deny}</Button>
      </div>
    </form>
  {/if}
</section>

<style>
  .approve {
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

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }

  .link {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }
</style>
