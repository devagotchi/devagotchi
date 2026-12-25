<!-- JoinView: the welcome page of a customer the team added (POA&M 325), in each state. Ready: who they are and the address they sign in with, what they receive (the plan, a grant, their own address), the team's note and their offers, as the engine wrote them; then their password with its strength. A link used or expired: sign in, or ask for a password reset. Draws only: +page.svelte calls the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import PasswordField from "#coldlight/primitives/PasswordField/PasswordField.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import { content as t, withMin } from "./content.ts";
  import type { JoinView } from "./state.ts";

  interface Props {
    view: JoinView;
    saving?: boolean;
    error?: ApiError;
    onset?: (password: string) => void;
    onretry?: () => void;
  }

  let { view, saving = false, error, onset, onretry }: Props = $props();

  let password = $state("");

  const passwordError = $derived(error?.code.startsWith("password_") ? error.message : undefined);

  function set(event: SubmitEvent) {
    event.preventDefault();
    if (password) onset?.(password);
  }
</script>

<PageShell title={t.title} summary={t.summary} width="reading">
  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        {#if onretry}<Button onclick={onretry}>{t.retry}</Button>{/if}
      {/snippet}
    </Notice>
  {:else if view.kind === "spent"}
    <Notice tone="warning" title={t.spent.title} live>
      {t.spent.body}
      {#snippet next()}
        <span class="links">
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own sign-in page -->
          <a class="link" href={t.paths.signIn} data-sveltekit-reload>{t.spent.signIn}</a>
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the reset page, without this spent link -->
          <a class="link" href={t.paths.reset} data-sveltekit-reload>{t.spent.reset}</a>
        </span>
      {/snippet}
    </Notice>
  {:else if view.kind === "ready"}
    {@const check = view.check}
    {@const min = check.password_min}
    <Notice tone="success" title={t.ready.hello(check.first_name)}>
      {#if check.receives.length > 0}
        <p class="label">{t.ready.receives}</p>
        <List items={check.receives} key={(line) => line} label={t.ready.receives} density="compact">
          {#snippet item(line)}{line}{/snippet}
        </List>
      {/if}
      {#if check.note}
        <p class="label">{t.ready.note}</p>
        <blockquote class="quote">{check.note}</blockquote>
      {/if}
      {#if check.offers.length > 0}
        <p class="label">{t.ready.offers}</p>
        <List items={check.offers} key={(line) => line} label={t.ready.offers} density="compact">
          {#snippet item(line)}{line}{/snippet}
        </List>
      {/if}
    </Notice>
    <Reveal>
      <Card title={t.set.card} emphasis="raised">
        <form class="form" onsubmit={set}>
          <!-- The address they sign in with: shown, and saved with the password by the browser. -->
          <Field label={t.set.email} type="email" value={check.email} hint={t.set.emailHint} autocomplete="username" readonly />
          <PasswordField label={t.set.password} bind:value={password} words={t.password} {min} known={[check.email]} hint={withMin(t.set.hint, min)} required error={passwordError} />
          {#if error && !passwordError}
            <Notice tone="danger" title={t.refusals[error.code] ?? t.refusedTitle} live>{error.message}</Notice>
          {/if}
          <p class="muted small">{t.set.next}</p>
          <div class="actions">
            <Button tone="accent" type="submit" busy={saving} disabled={!password}>{t.set.submit}</Button>
          </div>
        </form>
      </Card>
    </Reveal>
  {:else}
    <Notice tone="success" title={t.done.title} live>
      {t.done.body}
      {#snippet next()}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the page the engine names, which finishes the account -->
        <a class="link" href={view.next} data-sveltekit-reload>{t.done.next}</a>
      {/snippet}
    </Notice>
  {/if}
</PageShell>

<style>
  .form {
    display: grid;
    gap: var(--cl-space-s);
  }

  .actions,
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
  }

  .label {
    margin: var(--cl-space-xs) 0 0;
    font: var(--cl-type-label);
  }

  .label:first-child {
    margin-block-start: 0;
  }

  .quote {
    margin: var(--cl-space-xs) 0;
    padding-inline-start: var(--cl-space-s);
    border-inline-start: var(--cl-line-thick) solid var(--cl-color-accent-fg);
    white-space: pre-line;
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    font: var(--cl-type-small);
  }

  .link {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }
</style>
