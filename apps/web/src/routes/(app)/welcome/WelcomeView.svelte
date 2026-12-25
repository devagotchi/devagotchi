<!-- WelcomeView: the profile gate (ADR 0020): an account that lacks what its kind of account is required to say finishes it here before anything else: a username checked as it is typed (identity_username_check), a first and a last name, an email when the password signs in with none (or Fill from Google, which links Google and fills them), and an age attestation held to the age its account needs; each name and the age only as the operator's sign-up fields ask them of its kind (POA&M 325: not shown when not asked, marked optional when only asked); then the dashboard. The engine keeps them in Postgres (identity_profile_set). -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type { UsernameAnswer } from "../../../api/generated/identity.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import type { AgeAnswer, Ask, FieldAsks } from "../../../api/generated/identity.ts";
  import { content as t } from "./content.ts";
  import { complete, kept, suggestion, takeable, type ProfileChoice, type WelcomeState } from "./state.ts";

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
  let first = $state("");
  let last = $state("");
  let email = $state("");
  let age = $state<AgeAnswer | "">("");
  let started = $state(false);
  const ages: Array<{ value: AgeAnswer | ""; label: string }> = [
    { value: "", label: t.ages.choose },
    { value: "eighteen_or_older", label: t.ages.eighteen_or_older },
    { value: "sixteen_or_seventeen", label: t.ages.sixteen_or_seventeen },
    { value: "under_sixteen", label: t.ages.under_sixteen },
  ];

  // The form starts from what the engine has, once.
  $effect(() => {
    if (view.kind !== "shown" || started) return;
    const profile = view.profile;
    username = suggestion(profile);
    // A first and last name kept, else the display name split once at its first space.
    const placeholder = ["owner", "your account"].includes(profile.name.trim().toLowerCase());
    const [given = "", ...family] = placeholder ? [] : profile.name.trim().split(/\s+/);
    first = profile.first_name ?? given;
    last = profile.last_name ?? family.join(" ");
    email = profile.email ?? "";
    started = true;
  });

  $effect(() => {
    if (started) onusername?.(username);
  });

  /** A field's label: as it is when required, marked optional when only asked. */
  const label = (words: string, ask: Ask) => (ask === "required" ? words : t.optional(words));
  /** What this kind of account is asked: the engine's, everything until it is read. */
  const fields = $derived<FieldAsks>(
    view.kind === "shown" ? view.profile.fields : { first_name: "required", last_name: "required", username: "required", email: "required", age: "required" },
  );
  const current = $derived(check && check.name === kept(username) ? check : undefined);
  const refused = $derived(current !== undefined && !takeable(current, username));
  const choice = $derived<ProfileChoice>({ username: kept(username), first_name: first.trim(), last_name: last.trim(), email: email.trim(), age });
  const ready = $derived(view.kind === "shown" && takeable(check, username) && complete(view.profile, choice));
  const refusedAge = $derived(saveError?.code === "too_young" ? saveError.message : undefined);

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (ready) onsave?.(choice);
  }
</script>

<div class="welcome">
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
          {#if fields.first_name !== "not_asked" || fields.last_name !== "not_asked"}
            <div class="pair">
              {#if fields.first_name !== "not_asked"}
                <Field label={label(t.first, fields.first_name)} bind:value={first} autocomplete="given-name" required={fields.first_name === "required"} />
              {/if}
              {#if fields.last_name !== "not_asked"}
                <Field label={label(t.last, fields.last_name)} bind:value={last} autocomplete="family-name" required={fields.last_name === "required"} />
              {/if}
            </div>
          {/if}
          {#if view.profile.sign_in_email}
            <Field label={t.email} value={view.profile.sign_in_email} readonly hint={t.signsIn} />
          {:else}
            <Field label={t.email} type="email" bind:value={email} autocomplete="email" hint={t.emailHint} required />
          {/if}
          {#if fields.age !== "not_asked"}
            <Select
              label={label(t.age, fields.age)}
              options={ages}
              bind:value={age}
              hint={t.ageHint(view.profile.age_required)}
              required={fields.age === "required"}
              error={refusedAge}
            />
          {/if}
          {#if saveError && !refusedAge}
            <Notice tone="danger" title={t.refusals[saveError.code] ?? t.refusedTitle} live>{saveError.message}</Notice>
          {/if}
          <div class="actions">
            <Button tone="accent" type="submit" busy={saving} disabled={!ready}>{t.save}</Button>
          </div>
        </form>
      </Card>
    </Reveal>
  {/if}
</div>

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

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16ch), 1fr));
    gap: var(--cl-space-s);
  }
</style>
