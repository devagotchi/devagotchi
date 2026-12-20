<!-- WelcomeView: finishing an account after the claim or a sign-up: a username checked as it is typed (identity_username_check), a name and an email, or Fill from Google, which links Google and fills them; then the dashboard. The engine keeps them in Postgres (identity_profile_set). -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type { UsernameAnswer } from "../../../api/generated/identity.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import { content as t } from "./content.ts";
  import { kept, suggestion, takeable, type ProfileChoice, type WelcomeState } from "./state.ts";

  interface Props {
    view: WelcomeState;
    /** The engine's answer for the username as typed; undefined while it is asked. */
    check?: UsernameAnswer;
    saving?: boolean;
    saveError?: ApiError;
    /** The username changed: ask the engine about it. */
    onusername?: (typed: string) => void;
    onsave?: (choice: ProfileChoice) => void;
  }

  let { view, check, saving = false, saveError, onusername, onsave }: Props = $props();

  let username = $state("");
  let name = $state("");
  let email = $state("");
  let started = $state(false);

  // The form starts from what the engine has, once.
  $effect(() => {
    if (view.kind !== "shown" || started) return;
    const profile = view.profile;
    username = suggestion(profile);
    name = ["owner", "your account"].includes(profile.name.trim().toLowerCase()) ? "" : profile.name;
    email = profile.email ?? "";
    started = true;
  });

  $effect(() => {
    if (started) onusername?.(username);
  });

  const current = $derived(check && check.name === kept(username) ? check : undefined);
  const refused = $derived(current !== undefined && !takeable(current, username));
  const ready = $derived(takeable(check, username) && name.trim().length > 0);

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (ready) onsave?.({ username: kept(username), name: name.trim(), email: email.trim() });
  }
</script>

<main class="welcome">
  <Reveal>
    <header class="head">
      <Visual kind="person" size="large" />
      <div class="words">
        <h1>{t.title}</h1>
        <p class="intro">{t.intro}</p>
      </div>
    </header>
  </Reveal>

  {#if view.kind === "loading"}
    <p class="intro">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>{view.error.message}</Notice>
  {:else}
    <Reveal>
      <Card title={t.card} emphasis="raised">
        {#if view.profile.google.href}
          <div class="google">
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own Google sign-in, which links it and comes back here -->
            <a class="fill" href={view.profile.google.href} rel="external">{t.google.label}</a>
            <span class="small">{t.google.body}</span>
          </div>
        {:else if view.profile.google.linked}
          <p class="small">{t.googleLinked}</p>
        {/if}
        <form class="form" onsubmit={submit}>
          <Field
            label={t.username}
            bind:value={username}
            autocomplete="username"
            spellcheck="false"
            required
            hint={refused ? t.usernameHint : (current?.message ?? (username ? t.checking : t.usernameHint))}
            error={refused ? current?.message : undefined}
          />
          <Field label={t.name} bind:value={name} autocomplete="name" required />
          {#if view.profile.sign_in_email}
            <Field label={t.email} value={view.profile.sign_in_email} readonly hint={t.signsIn} />
          {:else}
            <Field label={t.email} type="email" bind:value={email} autocomplete="email" hint={t.emailHint} />
          {/if}
          {#if saveError}
            <Notice tone="danger" title={t.refusals[saveError.code] ?? t.refusedTitle} live>{saveError.message}</Notice>
          {/if}
          <div class="actions">
            <Button tone="accent" type="submit" busy={saving} disabled={!ready}>{t.save}</Button>
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's root, which sends each person to their own place -->
            <a class="later" href={t.paths.next} data-sveltekit-reload>{t.skip}</a>
          </div>
        </form>
      </Card>
    </Reveal>
  {/if}
</main>

<style>
  .welcome {
    display: grid;
    gap: var(--cl-space-m);
    max-inline-size: var(--cl-size-measure);
    margin-inline: auto;
    padding: var(--cl-space-l) var(--cl-space-s);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-s);
  }

  .words {
    display: grid;
    gap: var(--cl-space-2xs);
  }

  h1 {
    margin: 0;
    font: var(--cl-type-title);
  }

  .intro,
  .small {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    font: var(--cl-type-small);
  }

  .google {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-xs);
    margin-block-end: var(--cl-space-s);
  }

  /* Fill from Google: a button-like link, flat with depth, rising under a pointer. */
  .fill {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
    text-decoration: none;
    box-shadow: var(--cl-elevation-rest);
    transition:
      box-shadow var(--cl-duration-fast) var(--cl-easing-standard),
      translate var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .fill:hover {
    box-shadow: var(--cl-elevation-lift);
    translate: 0 calc(-1 * var(--cl-line-thin));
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

  .later {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-label);
  }
</style>
