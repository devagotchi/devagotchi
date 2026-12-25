<!-- InvitesView: Cloud Admin › Sign-ups › Invites (ADR 0020, POA&M 316). Make an invite (one person or many, live for some days, a plan, an early-adopter offer; sent to one person, with the team's note and its offers, and the friendly address their space gets, POA&M 322), previewed first, its link and code shown this once and its message emailed or shown to hand over; every invite, newest first, with its state, how it went out and whether it was opened, its uses, and who took it with what that made, as the engine read it back; revoke one. Staff without invites:manage only see. Draws only: +page.svelte calls the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { InviteAccepted, InviteAddress, InviteAddressIn, InviteOffer, InviteRow } from "../../../../../api/generated/tenancy.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import { content as t } from "./content.ts";
  import InviteForm from "./InviteForm.svelte";
  import InviteMessage from "./InviteMessage.svelte";
  import { day, type InviteChoice, type InvitesState } from "./state.ts";

  interface Props {
    view: InvitesState;
    nav?: PageNav;
    /** The engine's latest answer about the friendly address in the form. */
    address?: InviteAddress;
    /** What the form starts with, beside the site's note. */
    start?: Partial<InviteChoice>;
    onmake?: (choice: InviteChoice) => void;
    onpreview?: (choice: InviteChoice) => void;
    onrevoke?: (id: string) => void;
    onretry?: () => void;
    onaddress?: (asked: InviteAddressIn) => void;
  }

  let { view, nav, address, start, onmake, onpreview, onrevoke, onretry, onaddress }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view.invites : undefined);
  const columns = [
    { key: "invite", label: t.list.columns.invite },
    { key: "state", label: t.list.columns.state },
    { key: "sent", label: t.list.columns.sent },
    { key: "uses", label: t.list.columns.uses },
    { key: "expires", label: t.list.columns.expires },
    { key: "gives", label: t.list.columns.gives },
    { key: "by", label: t.list.columns.by },
    { key: "actions", label: t.list.columns.actions, labelHidden: true },
  ];
  const tone = (state: string) => (state === "live" ? "success" : state === "revoked" ? "danger" : "neutral");
  /** An invite's offers in words, for the list: each one's label, the engine's. */
  const offersOf = (offers: InviteOffer[] | null | undefined) => (offers ?? []).map((offer) => offer.label);
  /** What taking it made, as the engine read it back. */
  const madeOf = (made: InviteAccepted) =>
    [
      t.list.took(made.plan_name),
      made.basis === "comped" ? t.list.early(made.cohort) : "",
      ...offersOf(made.offers),
      made.home ? t.list.ownSpace : t.list.spaceMade(day(made.space_made_at)),
      made.addresses?.length ? t.list.answers(made.addresses.join(", ")) : "",
      made.admitted ? "" : t.list.waiting,
    ]
      .filter(Boolean)
      .join(", ");
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={t.refusals[error.code] ?? title} live>
    {error.message}
    {#snippet next()}
      {#if onretry}<Button onclick={onretry}>{t.retry}</Button>{/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet cell(row: InviteRow, key: string)}
  {#if key === "invite"}
    <span class="who">{row.label || t.list.ending(row.hint)}{#if row.email}<span class="id">{row.email}</span>{/if}<code class="id">{t.list.ending(row.hint)}</code></span>
  {:else if key === "state"}
    <Badge tone={tone(row.state)}>{t.list.states[row.state] ?? row.state}</Badge>
  {:else if key === "sent"}
    <span class="who">{row.sent_via ? (t.list.sent[row.sent_via] ?? row.sent_via) : t.list.notSent}{#if row.sent_via}<span class="id">{row.opened_at ? t.list.opened(t.time(row.opened_at)) : t.list.notOpened}</span>{/if}</span>
  {:else if key === "uses"}
    {t.list.uses(row.uses, row.uses_max)}
  {:else if key === "expires"}
    {day(row.expires_at)}
  {:else if key === "gives"}
    {[row.plan_name ?? t.form.defaultPlan, row.basis === "comped" ? t.list.early(row.cohort) : "", ...offersOf(row.offers), row.address ? t.list.at(row.address) : ""]
      .filter(Boolean)
      .join(", ")}
  {:else if key === "by"}
    {#if row.used_by.length === 0}{t.list.nobody}{/if}
    {#each row.used_by as use (use.tenant + use.used_at)}
      <span class="who">{use.username}{#if use.made}<span class="id">{madeOf(use.made)}</span>{/if}</span>
    {/each}
  {:else if key === "actions" && shown?.can_change && row.state === "live"}
    {@const busy = view.kind === "shown" && view.busy === row.id}
    <Button aria-label={t.list.revokeLabel(row.label || row.hint)} {busy} onclick={() => onrevoke?.(row.id)}>{t.list.revoke}</Button>
  {/if}
{/snippet}

{#snippet status()}
  {#if shown}<Badge tone="accent">{t.rule[shown.sign_up] ?? shown.sign_up}</Badge>{/if}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status}>
  {#if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, t.refusedTitle)}
  {:else}
    {#if view.error}
      {@render refusal(view.error, t.changeRefused)}
    {/if}
    {#if view.made}
      {#if view.made.message}
        <InviteMessage message={view.made.message} sent={view.made.invite.sent_via === "email" ? "email" : "link"} emailError={view.made.email_error} />
      {/if}
      <Notice tone="success" title={t.made.title} live={!view.made.message}>
        {t.made.body}
        <div class="made">
          <span class="note">{t.made.link}</span>
          <Code display="text" code={view.made.link} copyLabel={t.made.copy} copiedLabel={t.made.copied} copyFailedLabel={t.made.copyFailed} />
          <span class="note">{t.made.code}</span>
          <Code code={view.made.code} copyLabel={t.made.copy} copiedLabel={t.made.copied} copyFailedLabel={t.made.copyFailed} />
        </div>
      </Notice>
    {/if}
    {#if view.invites.can_change}
      <InviteForm invites={view.invites} busy={view.busy} {address} {start} {onmake} {onpreview} {onaddress} />
      {#if view.preview}<InviteMessage message={view.preview} sent="preview" />{/if}
    {:else}
      <Notice tone="info" title={t.staffOnly} />
    {/if}
    <Table caption={t.list.caption} {columns} rows={view.invites.invites} rowKey={(row) => row.id} {cell}>
      {#snippet empty()}
        <Notice tone="info" title={t.list.empty.title}>{t.list.empty.body}</Notice>
      {/snippet}
    </Table>
  {/if}
</PageShell>

<style>
  .made {
    display: grid;
    gap: var(--cl-space-2xs);
    margin-block-start: var(--cl-space-xs);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .who {
    display: grid;
  }

  .id {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }
</style>
