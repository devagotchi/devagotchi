<!-- WhoCard: who a customer is, as the engine answered (tenancy_customer_get): their name, username and email, how they can sign in now (a password, a passkey, a provider, a welcome link not used yet, or nothing), when they joined and were last active, their space's addresses, and the invite they came in by with its note and offers. Draws only. -->
<script lang="ts">
  import type { CustomerAnswer } from "../../../../../api/generated/tenancy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import { content as t } from "./content.ts";
  import { signInOf, type SignIn } from "./state.ts";

  interface Props {
    answer: CustomerAnswer;
  }

  let { answer }: Props = $props();

  const row = $derived(answer.customer);
  const signIn = $derived(signInOf(answer));

  function said(sign: SignIn): string {
    switch (sign.kind) {
      case "password":
        return t.signIn.password;
      case "passkey":
        return t.signIn.passkey;
      case "provider":
        return t.signIn.provider(sign.providers);
      case "welcome":
        return t.signIn.welcome(t.day(sign.until));
      case "lapsed":
        return t.signIn.lapsed;
      case "unsecured":
        return t.signIn.unsecured;
    }
  }

  const ready = $derived(signIn.kind === "password" || signIn.kind === "passkey" || signIn.kind === "provider");
</script>

<Card title={t.who.title}>
  <dl class="facts">
    <div class="fact"><dt>{t.who.name}</dt><dd>{row.name ?? t.who.none}</dd></div>
    <div class="fact"><dt>{t.who.username}</dt><dd>{row.username ? t.username(row.username) : t.who.none}</dd></div>
    <div class="fact"><dt>{t.who.email}</dt><dd>{row.email ?? t.who.none}</dd></div>
    <div class="fact">
      <dt>{t.who.signIn}</dt>
      <dd><Badge tone={ready ? "success" : "warning"}>{said(signIn)}</Badge></dd>
    </div>
    <div class="fact"><dt>{t.who.joined}</dt><dd>{t.time(answer.joined_at)}</dd></div>
    <div class="fact"><dt>{t.who.active}</dt><dd>{row.last_active ? t.time(row.last_active) : t.who.never}</dd></div>
  </dl>
  {#if row.made_by}<p class="note">{t.who.madeBy(row.made_by)}</p>{/if}

  <h3 class="subtitle">{t.who.space}</h3>
  <p class="note"><code class="code">{row.tenant}</code></p>
  {#if answer.addresses.length === 0}
    <p class="note">{t.who.noAddress}</p>
  {:else}
    <ul class="list" aria-label={t.who.addresses}>
      {#each answer.addresses as address (address.host)}
        <li class="item"><span class="host">{address.host}</span> <Badge>{t.who.kinds[address.kind] ?? address.kind}</Badge></li>
      {/each}
    </ul>
  {/if}

  <h3 class="subtitle">{t.invite.title}</h3>
  {#if answer.invite}
    {@const invite = answer.invite}
    <p class="note">{t.invite.label} <code class="code">{invite.id}</code> · {t.invite.by(invite.created_by, t.day(invite.created_at))}{#if invite.sent_via} · {t.invite.sentVia[invite.sent_via] ?? invite.sent_via}{/if}</p>
    {#if invite.note}
      <p class="label">{t.invite.note}</p>
      <p class="quote">{invite.note}</p>
    {/if}
    {#if invite.offers && invite.offers.length > 0}
      <p class="label">{t.invite.offers}</p>
      <ul class="list" aria-label={t.invite.offers}>
        {#each invite.offers as offer, index (index)}<li class="item">{offer.label}</li>{/each}
      </ul>
    {/if}
  {:else}
    <p class="note">{t.invite.none}</p>
  {/if}
</Card>

<style>
  .facts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(18ch, 100%), 1fr));
    gap: var(--cl-space-s);
    margin: 0 0 var(--cl-space-xs);
  }

  .fact {
    display: grid;
    gap: var(--cl-space-3xs);
    align-content: start;
  }

  .fact dt,
  .label {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .fact dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .subtitle {
    margin: var(--cl-space-s) 0 var(--cl-space-2xs);
    font: var(--cl-type-label);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
    overflow-wrap: anywhere;
  }

  .quote {
    margin: 0 0 var(--cl-space-2xs);
    white-space: pre-line;
  }

  .code {
    font: var(--cl-type-code);
  }

  .list {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .item {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
    align-items: center;
    overflow-wrap: anywhere;
  }

  .host {
    font: var(--cl-type-code);
  }
</style>
