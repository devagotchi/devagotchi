<!-- SignUpView: the sign-up page in each state (ADR 0020): the rule now, an invite code (from the link or typed, checked before the form is sent) with what it gives (POA&M 316: what they receive, the team's note, its offers), and the fields the operator's sign-up fields ask of a customer on that plan (POA&M 325; a field not asked is not shown, one asked is marked optional): a username and an email, both signing in (an invite sent to one address fills it); a first and a last name; the password with its strength; an age attestation held to the plan the person gets. An invite to an address that has an account here is taken into it instead: accepted by that account signed in, or signed in to first. Once made, where the space answers when the invite proposed a friendly address (POA&M 322): at it, or why not. Draws only: +page.svelte calls the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type { AgeAnswer, Ask } from "../../../api/generated/identity.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import PasswordField from "#coldlight/primitives/PasswordField/PasswordField.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import { content as t, withMin } from "./content.ts";
  import InviteDetails from "./InviteDetails.svelte";
  import { ageOf, blankPerson, fieldOf, fieldsOf, sendable, type PersonChoice, type SignUpView } from "./state.ts";

  interface Props {
    view: SignUpView;
    saving?: boolean;
    checking?: boolean;
    error?: ApiError;
    oncheck?: (code: string) => void;
    onsignup?: (person: PersonChoice, invite: string) => void;
    /** Takes the invite into the account signed in. */
    onaccept?: (invite: string) => void;
    onretry?: () => void;
  }

  let { view, saving = false, checking = false, error, oncheck, onsignup, onaccept, onretry }: Props = $props();

  let invite = $state("");
  let person = $state<PersonChoice>(blankPerson());
  let started = $state(false);

  $effect(() => {
    if (view.kind === "form" && !started) {
      invite = view.invite;
      started = true;
    }
  });
  // An invite sent to one address fills it in; the engine takes it from that address alone.
  $effect(() => {
    const email = view.kind === "form" ? view.check?.email : undefined;
    if (email && person.email === "") person.email = email;
  });
  const taken = $derived(view.kind === "form" && view.check?.live === true && view.check.account === true);

  /** A field's label: as it is when required, marked optional when only asked. */
  const label = (words: string, ask: Ask) => (ask === "required" ? words : t.optional(words));
  const at = $derived(error ? fieldOf(error.code) : undefined);
  const said = (field: string) => (error && at === field ? error.message : undefined);
  const ages: Array<{ value: AgeAnswer | ""; label: string }> = [
    { value: "", label: t.ages.choose },
    { value: "eighteen_or_older", label: t.ages.eighteen_or_older },
    { value: "sixteen_or_seventeen", label: t.ages.sixteen_or_seventeen },
    { value: "under_sixteen", label: t.ages.under_sixteen },
  ];

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (view.kind === "form" && sendable(view, person)) onsignup?.(person, invite.trim());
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
  {:else if view.kind === "none"}
    <Notice tone="info" title={t.none.title}>
      {t.none.body}
      {#snippet next()}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own sign-in page -->
        <a class="link" href={t.paths.signIn} data-sveltekit-reload>{t.signIn}</a>
      {/snippet}
    </Notice>
  {:else if view.kind === "made"}
    <Notice tone="success" title={t.made.title} live>
      {#if view.address}
        <p class="said">
          <strong>{view.address.given ? t.made.given : t.made.kept}</strong>
          {view.address.message}
        </p>
        {#if view.waiting}{t.made.waiting}{/if}
      {:else}
        {view.waiting ? t.made.waiting : t.made.in}
      {/if}
      {#snippet next()}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's root, which sends each person to their own place -->
        <a class="link" href={view.next} data-sveltekit-reload>{t.made.open}</a>
      {/snippet}
    </Notice>
  {:else}
    {@const age = ageOf(view)}
    {@const min = view.answer.password_min}
    {@const fields = fieldsOf(view)}
    <Reveal>
      <Card title={t.card} emphasis="raised">
        <div class="lead">
          <Visual kind="person" size="medium" />
          <p class="muted">{t.rule[view.answer.mode] ?? ""}</p>
        </div>
        <form class="form" onsubmit={submit}>
          <div class="invite">
            <Field
              label={t.invite}
              bind:value={invite}
              hint={view.answer.mode === "closed" ? t.inviteRequired : t.inviteHint}
              autocomplete="off"
              spellcheck="false"
              autocapitalize="characters"
              required={view.answer.mode === "closed"}
              error={said("invite") ?? (view.check && !view.check.live ? t.inviteDead : undefined)}
            />
            <Button type="button" busy={checking} disabled={!invite.trim()} onclick={() => oncheck?.(invite.trim())}>{t.check}</Button>
          </div>
          {#if view.check?.live}
            <InviteDetails check={view.check} />
          {/if}
          {#if taken && view.check?.yours}
            <Notice tone="info" title={t.yours.title}>
              {t.yours.body}
              {#snippet next()}
                <Button tone="accent" emphasis="solid" busy={saving} onclick={() => onaccept?.(invite.trim())}>{t.yours.accept}</Button>
              {/snippet}
            </Notice>
          {:else if taken}
            <Notice tone="info" title={t.signInFirst.title}>
              {t.signInFirst.body}
              {#snippet next()}
                <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own sign-in page -->
                <a class="link" href={t.paths.signIn} data-sveltekit-reload>{t.signIn}</a>
              {/snippet}
            </Notice>
          {/if}
          {#if !taken}
          {#if fields.first_name !== "not_asked" || fields.last_name !== "not_asked"}
            <div class="pair">
              {#if fields.first_name !== "not_asked"}
                <Field label={label(t.first, fields.first_name)} bind:value={person.first_name} autocomplete="given-name" required={fields.first_name === "required"} error={said("first_name")} />
              {/if}
              {#if fields.last_name !== "not_asked"}
                <Field label={label(t.last, fields.last_name)} bind:value={person.last_name} autocomplete="family-name" required={fields.last_name === "required"} />
              {/if}
            </div>
          {/if}
          <Field
            label={t.username}
            bind:value={person.username}
            hint={t.usernameHint}
            autocomplete="username"
            spellcheck="false"
            autocapitalize="none"
            required
            error={said("username")}
          />
          <Field label={t.email} type="email" bind:value={person.email} hint={t.emailHint} autocomplete="email" required error={said("email")} />
          <PasswordField
            label={t.password}
            bind:value={person.password}
            words={t.password_}
            {min}
            known={[person.username, person.email]}
            hint={withMin(t.passwordHint, min)}
            required
            error={said("password")}
          />
          {#if fields.age !== "not_asked"}
            <Select label={label(t.age, fields.age)} options={ages} bind:value={person.age} hint={t.ageHint(age)} required={fields.age === "required"} error={said("age")} />
          {/if}
          {/if}
          {#if error && !at}
            <Notice tone="danger" title={t.refusals[error.code] ?? t.refusedTitle} live>{error.message}</Notice>
          {/if}
          {#if !taken}
            <div class="actions">
              <Button tone="accent" type="submit" busy={saving} disabled={!sendable(view, person)}>{t.submit}</Button>
              <span class="muted">
                {t.haveOne}
                <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own sign-in page -->
                <a class="link" href={view.answer.sign_in} data-sveltekit-reload>{t.signIn}</a>
              </span>
            </div>
          {/if}
        </form>
      </Card>
    </Reveal>
  {/if}
</PageShell>

<style>
  .lead {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-s);
  }

  .lead p {
    flex: 1 1 30ch;
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
    margin-block-start: var(--cl-space-s);
  }

  /* The code and its check on one line on a computer; the button under it on a phone. */
  .invite {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: end;
    gap: var(--cl-space-xs);
  }

  @media (width <= 40ch) {
    .invite {
      grid-template-columns: 1fr;
    }
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16ch), 1fr));
    gap: var(--cl-space-s);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-s);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .said {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    overflow-wrap: anywhere;
  }

  .link {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }
</style>
