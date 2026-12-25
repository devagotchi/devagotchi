<!-- AddView: Cloud Admin › Customers › Add a customer (POA&M 325). The form (AddForm); once they are added, what was made, as the engine answered: their name, which leads to Customers › Accounts, their space's address, their welcome link shown this once with a copy button and whether it was emailed to them, else the whole message to send them; then another customer. A refusal says why and nothing is made. Draws only: +page.svelte calls the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { InviteAddress, InviteAddressIn } from "../../../../../api/generated/tenancy.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import AddForm from "./AddForm.svelte";
  import { content as t } from "./content.ts";
  import { day, type AddressOffer, type AddState, type CustomerChoice } from "./state.ts";

  interface Props {
    view: AddState;
    nav?: PageNav;
    /** The engine's latest answer about the friendly address in the form. */
    address?: InviteAddress;
    /** What the form starts with, beside the site's note. */
    start?: Partial<CustomerChoice>;
    onadd?: (choice: CustomerChoice, offered: AddressOffer) => void;
    onaddress?: (asked: InviteAddressIn) => void;
    /** Another customer: the form again, empty. */
    onagain?: () => void;
    onretry?: () => void;
  }

  let { view, nav, address, start, onadd, onaddress, onagain, onretry }: Props = $props();
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={t.refusals[error.code] ?? title} live>
    {error.message}
    {#snippet next()}
      {#if onretry && view.kind === "refused"}<Button onclick={onretry}>{t.retry}</Button>{/if}
    {/snippet}
  </Notice>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav}>
  {#if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, t.refusedTitle)}
  {:else if view.made}
    {@const made = view.made}
    <Notice tone={made.email_error ? "warning" : "success"} title={t.made.title(made.name)} live>
      <p class="lead">{made.mailed ? t.made.emailed(made.email) : made.email_error ? t.made.emailFailed : t.made.handOver}</p>
      {#if made.email_error}<p class="note">{made.email_error}</p>{/if}
      <dl class="facts">
        <dt>{t.made.account}</dt>
        <dd>
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own Customers › Accounts -->
          <a class="link" href={t.paths.accounts}>{made.name}</a>
          <span class="note">{made.email}</span>
          <span class="note">{t.made.accountHint}</span>
        </dd>
        {#if made.address}
          <dt>{t.made.address}</dt>
          <dd>{made.address.message}</dd>
        {/if}
      </dl>
      <div class="made">
        <span class="note">{t.made.link}</span>
        <Code display="text" code={made.link} copyLabel={t.made.copy} copiedLabel={t.made.copied} copyFailedLabel={t.made.copyFailed} />
        <span class="note">{t.made.ends(day(made.expires_at))}</span>
        {#if !made.mailed}
          <span class="note">{t.made.message}</span>
          <Code display="text" code={made.message.body} copyLabel={t.made.copy} copiedLabel={t.made.copied} copyFailedLabel={t.made.copyFailed} />
        {/if}
      </div>
      {#if onagain}
        <div class="again"><Button onclick={onagain}>{t.made.another}</Button></div>
      {/if}
    </Notice>
  {:else}
    {#if view.error}
      {@render refusal(view.error, t.changeRefused)}
    {/if}
    <AddForm form={view.form} busy={view.busy} {address} {start} {onadd} {onaddress} />
  {/if}
</PageShell>

<style>
  .lead {
    margin: 0 0 var(--cl-space-xs);
  }

  .facts {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--cl-space-2xs) var(--cl-space-s);
    margin: 0 0 var(--cl-space-xs);
  }

  .facts dt {
    font: var(--cl-type-label);
  }

  .facts dd {
    display: grid;
    margin: 0;
    overflow-wrap: anywhere;
  }

  .made {
    display: grid;
    gap: var(--cl-space-2xs);
    min-inline-size: 0;
  }

  .again {
    margin-block-start: var(--cl-space-s);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .link {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }
</style>
