<!-- ClaimView: the claim page in each state (ADR 0020). Step 1: the code from the link and the built-in account's password, with its strength as it is typed; beside it, a fresh link by email to the install's owner address when the hub can send one, else what it needs. Step 2: the operator's own sign-in, what staff need and no customer field (username and email, both signing in; first and last name; ADR 0020, amended 2026-12-25). Then on to Cloud Admin's setup guide. Draws only: the page's +page.svelte calls the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import PasswordField from "#coldlight/primitives/PasswordField/PasswordField.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import { content as t, withMin } from "./content.ts";
  import type { Ask, FieldAsks } from "../../../api/generated/identity.ts";
  import { blankOperator, fieldOf, filled, mailNeeds, operatorOf, type ClaimView, type MailAsk, type OperatorChoice } from "./state.ts";

  interface Props {
    view: ClaimView;
    saving?: boolean;
    /** The engine's refusal of the last step sent. */
    error?: ApiError;
    /** Where asking for a fresh claim link by email stands. */
    mail?: MailAsk;
    onclaim?: (code: string, password: string) => void;
    onmaster?: (person: OperatorChoice) => void;
    onmail?: () => void;
    onretry?: () => void;
  }

  let { view, saving = false, error, mail = { kind: "idle" }, onclaim, onmaster, onmail, onretry }: Props = $props();

  let code = $state("");
  let builtin = $state("");
  let person = $state<OperatorChoice>(blankOperator());
  let started = $state(false);

  // The code from the link fills the field once.
  $effect(() => {
    if (view.kind === "open" && !started) {
      code = view.code;
      started = true;
    }
  });

  const at = $derived(error ? fieldOf(error.code) : undefined);
  const said = (field: string) => (error && at === field ? error.message : undefined);

  function claim(event: SubmitEvent) {
    event.preventDefault();
    if (code.trim() && builtin) onclaim?.(code.trim(), builtin);
  }

  function master(event: SubmitEvent, fields: FieldAsks) {
    event.preventDefault();
    if (filled(person, fields)) onmaster?.(operatorOf(person, fields));
  }

  /** A field's label: as it is when required, marked optional when only asked. */
  const label = (words: string, ask: Ask) => (ask === "required" ? words : t.optional(words));
</script>

<PageShell title={t.title} summary={t.summary} width="reading">
  {#snippet status()}
    {#if view.kind === "open"}<span class="step">{t.steps.one}</span>{/if}
    {#if view.kind === "master"}<span class="step">{t.steps.two}</span>{/if}
  {/snippet}

  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        {#if onretry}<Button onclick={onretry}>{t.retry}</Button>{/if}
      {/snippet}
    </Notice>
  {:else if view.kind === "open"}
    {@const min = view.answer.password_min}
    <Reveal>
      <Card title={t.open.card} emphasis="raised">
        <div class="lead">
          <Visual kind="hub" size="medium" />
          <p class="muted">{t.open.intro}</p>
        </div>
        <Disclosure label={t.open.why}><p class="muted">{t.open.whyBody}</p></Disclosure>
        <form class="form" onsubmit={claim}>
          <Field
            label={t.open.code}
            bind:value={code}
            hint={t.open.codeHint}
            autocomplete="off"
            spellcheck="false"
            autocapitalize="characters"
            required
            error={said("code")}
          />
          <PasswordField
            label={t.open.password}
            bind:value={builtin}
            words={t.password}
            {min}
            known={[view.answer.builtin_username]}
            hint={withMin(t.open.passwordHint, min)}
            required
            error={said("password")}
          />
          {#if error && !at}
            <Notice tone="danger" title={t.refusals[error.code] ?? t.refusedTitle} live>{error.message}</Notice>
          {/if}
          <div class="actions">
            <Button tone="accent" type="submit" busy={saving} disabled={!code.trim() || !builtin}>{t.open.submit}</Button>
          </div>
        </form>
      </Card>
    </Reveal>
    {#if view.answer.mail}
      {@const can = view.answer.mail}
      {@const needs = mailNeeds(can)}
      <Card title={t.mail.card}>
        {#if needs}
          <Notice tone="info" title={t.mail.cannotTitle}>{t.mail.needs[needs]}</Notice>
          <Disclosure label={t.mail.forServer}><p class="muted">{t.mail.forServerBody}</p></Disclosure>
        {:else if mail.kind === "sent"}
          <Notice tone="success" title={t.mail.sentTitle} live>{t.mail.sent(mail.minutes)}</Notice>
        {:else}
          <p class="muted">{t.mail.intro(can.minutes)}</p>
          {#if mail.kind === "refused"}
            <Notice
              tone={mail.error.code === "rate_limited" || mail.error.code === "already_sent" ? "warning" : "danger"}
              title={t.refusals[mail.error.code] ?? t.refusedTitle}
              live
            >
              {mail.error.message}
            </Notice>
          {/if}
          <div class="actions">
            <Button onclick={onmail} busy={mail.kind === "sending"}>{t.mail.submit}</Button>
          </div>
        {/if}
      </Card>
    {/if}
  {:else if view.kind === "master"}
    {@const min = view.answer.password_min}
    {@const fields = view.answer.fields}
    <Reveal>
      <Card title={t.master.card} emphasis="raised">
        <div class="lead">
          <Visual kind="person" size="medium" />
          <p class="muted">{t.master.intro}</p>
        </div>
        <form class="form" onsubmit={(event) => master(event, fields)}>
          {#if fields.first_name !== "not_asked" || fields.last_name !== "not_asked"}
            <div class="pair">
              {#if fields.first_name !== "not_asked"}
                <Field label={label(t.master.first, fields.first_name)} bind:value={person.first_name} autocomplete="given-name" required={fields.first_name === "required"} error={said("first_name")} />
              {/if}
              {#if fields.last_name !== "not_asked"}
                <Field label={label(t.master.last, fields.last_name)} bind:value={person.last_name} autocomplete="family-name" required={fields.last_name === "required"} />
              {/if}
            </div>
          {/if}
          <Field
            label={t.master.username}
            bind:value={person.username}
            hint={t.master.usernameHint}
            autocomplete="username"
            spellcheck="false"
            autocapitalize="none"
            required
            error={said("username")}
          />
          <Field
            label={t.master.email}
            type="email"
            bind:value={person.email}
            hint={t.master.emailHint}
            autocomplete="email"
            required
            error={said("email")}
          />
          <PasswordField
            label={t.master.password}
            bind:value={person.password}
            words={t.password}
            {min}
            known={[person.username, person.email]}
            hint={withMin(t.master.passwordHint, min)}
            required
            error={said("password")}
          />
          {#if error && !at}
            <Notice tone="danger" title={t.refusals[error.code] ?? t.refusedTitle} live>{error.message}</Notice>
          {/if}
          <div class="actions">
            <Button tone="accent" type="submit" busy={saving} disabled={!filled(person, fields)}>{t.master.submit}</Button>
          </div>
          <p class="muted small">{t.master.later}</p>
        </form>
      </Card>
    </Reveal>
  {:else if view.kind === "made"}
    <Notice tone="success" title={t.made.title} live>{t.made.body}</Notice>
  {:else}
    {@const words = view.kind === "done" ? t.done : t.notHere}
    <Notice tone="info" title={words.title}>
      {words.body}
      {#snippet next()}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own sign-in page -->
        <a class="link" href={t.paths.signIn} data-sveltekit-reload>{t.done.signIn}</a>
      {/snippet}
    </Notice>
  {/if}
</PageShell>

<style>
  .lead {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-s);
    margin-block-end: var(--cl-space-s);
  }

  .lead p {
    flex: 1 1 30ch;
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
    margin-block-start: var(--cl-space-s);
  }

  /* First and last name side by side on a computer, one under the other on a phone. */
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16ch), 1fr));
    gap: var(--cl-space-s);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    font: var(--cl-type-small);
  }

  .step {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-label);
  }

  .link {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }
</style>
