<!-- ResetView: the reset page in each state. Without a token: the address or username, and a link mailed (said the same whether or not it has an account). With the link's token: the new password with its strength, then sign in. Draws only: +page.svelte calls the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import PasswordField from "#coldlight/primitives/PasswordField/PasswordField.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import { content as t, withMin } from "./content.ts";
  import type { ResetView } from "./state.ts";

  interface Props {
    view: ResetView;
    saving?: boolean;
    error?: ApiError;
    onask?: (login: string) => void;
    onset?: (password: string) => void;
    onretry?: () => void;
  }

  let { view, saving = false, error, onask, onset, onretry }: Props = $props();

  let login = $state("");
  let password = $state("");

  const passwordError = $derived(error?.code.startsWith("password_") ? error.message : undefined);

  function ask(event: SubmitEvent) {
    event.preventDefault();
    if (login.trim()) onask?.(login.trim());
  }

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
  {:else if view.kind === "ask"}
    {#if !view.answer.mail}
      <Notice tone="warning" title={t.refusals.no_mail ?? ""}>{t.ask.noMail}</Notice>
    {:else}
      <Reveal>
        <Card title={t.ask.card} emphasis="raised">
          <form class="form" onsubmit={ask}>
            <Field label={t.ask.login} bind:value={login} hint={t.ask.loginHint} autocomplete="username" spellcheck="false" autocapitalize="none" required />
            {#if error}
              <Notice tone="danger" title={t.refusals[error.code] ?? t.refusedTitle} live>{error.message}</Notice>
            {/if}
            <div class="actions">
              <Button tone="accent" type="submit" busy={saving} disabled={!login.trim()}>{t.ask.submit}</Button>
            </div>
          </form>
        </Card>
      </Reveal>
    {/if}
  {:else if view.kind === "asked"}
    <Notice tone="success" title={t.asked.title} live>{t.asked.body(view.minutes)}</Notice>
  {:else if view.kind === "set"}
    {@const min = view.answer.password_min}
    <Reveal>
      <Card title={t.set.card} emphasis="raised">
        <form class="form" onsubmit={set}>
          <PasswordField label={t.set.password} bind:value={password} words={t.password} {min} hint={withMin(t.set.hint, min)} required error={passwordError} />
          {#if error && !passwordError}
            <Notice tone="danger" title={t.refusals[error.code] ?? t.refusedTitle} live>
              {error.message}
              {#snippet next()}
                <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- this page without the spent link, to ask again -->
                <a class="link" href={t.paths.again} data-sveltekit-reload>{t.ask.submit}</a>
              {/snippet}
            </Notice>
          {/if}
          <p class="muted small">{t.set.ends}</p>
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
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own sign-in page -->
        <a class="link" href={view.next} data-sveltekit-reload>{t.done.signIn}</a>
      {/snippet}
    </Notice>
  {/if}
</PageShell>

<style>
  .form {
    display: grid;
    gap: var(--cl-space-s);
  }

  .actions {
    display: flex;
    gap: var(--cl-space-s);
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
