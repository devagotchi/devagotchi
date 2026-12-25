<!-- InviteForm: making an invite (ADR 0020, POA&M 316): who it is for (only staff see it), one person or many, how long it lives, the plan it gives and an early-adopter offer; sent to one person, their address, the team's note (the site's words to start with, edited per invite) and the offers it carries (up to three, each a coupon's terms: a percentage off, once, for some months or for life); the friendly address their space gets (POA&M 322), proposed by the engine from who it is for and checked as staff type, where the hub gives addresses, the invite is for one person and the plan includes one; previewed before it is made. Draws only: the page asks the engine. -->
<script lang="ts">
  import type { InviteAddress, InviteAddressIn, InvitesAnswer } from "../../../../../api/generated/tenancy.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Checkbox from "#coldlight/primitives/Checkbox/Checkbox.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import { content } from "./content.ts";
  import { addressOffer, askOf, blankInvite, blankOffer, keptLabel, OFFERS_MAX, type InviteChoice } from "./state.ts";

  interface Props {
    invites: InvitesAnswer;
    /** What is being done: `make` or `preview`. */
    busy?: string;
    /** The engine's latest answer about the address; undefined until it is asked. */
    address?: InviteAddress;
    /** What the form starts with, beside the site's note. */
    start?: Partial<InviteChoice>;
    onmake?: (choice: InviteChoice) => void;
    onpreview?: (choice: InviteChoice) => void;
    /** Who it is for, the plan or the address changed: ask the engine about the address. */
    onaddress?: (asked: InviteAddressIn) => void;
  }

  let { invites, busy, address, start, onmake, onpreview, onaddress }: Props = $props();

  const t = content.form;
  // The site's note to start with; the person's own words from then on.
  let choice = $state<InviteChoice>(blankInvite());
  let started = $state(false);
  $effect(() => {
    if (!started) {
      choice = { ...blankInvite(invites.note ?? ""), ...start };
      started = true;
    }
  });
  const plans = $derived([{ value: "", label: t.defaultPlan }, ...invites.plans.map((plan) => ({ value: plan.id, label: plan.name }))]);
  const uses = [
    { value: "one", label: t.usesOne },
    { value: "many", label: t.usesMany },
  ];
  const toPerson = $derived(choice.email.trim() !== "");
  const durations = Object.entries(t.durations).map(([value, label]) => ({ value, label }));

  const offered = $derived(addressOffer(invites, choice));
  const planName = $derived((choice.plan ? invites.plans.find((plan) => plan.id === choice.plan) : invites.plans.find((plan) => plan.default))?.name ?? t.defaultPlan);
  // Who it is for, their email, the plan or the label typed changed: the engine is asked.
  $effect(() => {
    if (started && offered === "offered") onaddress?.(askOf(choice));
  });
  // The engine's label fills the field until staff type their own.
  $effect(() => {
    if (address && !choice.addressTyped && address.label !== choice.address) choice.address = address.label;
  });
  /** The engine's answer for exactly the label in the field. */
  const current = $derived(address && address.label === keptLabel(choice.address) ? address : undefined);
  const refused = $derived(current !== undefined && ["taken", "reserved", "invalid"].includes(current.state));
  const addressHint = $derived(
    choice.addressTyped && choice.address.trim() === "" ? t.addressEmpty : refused ? t.addressIntro(invites.address_suffix ?? "") : (current?.message ?? t.addressChecking),
  );

  /** The choice as sent: its address only where the form offers one. */
  const chosen = (): InviteChoice => ({ ...choice, address: offered === "offered" ? choice.address : "" });

  function make(event: SubmitEvent) {
    event.preventDefault();
    onmake?.(chosen());
  }
</script>

<Card title={t.title}>
  <form class="form" onsubmit={make}>
    <Field label={t.label} bind:value={choice.label} hint={t.labelHint} maxlength={80} />
    <fieldset class="group">
      <legend class="legend">{t.person}</legend>
      <Field label={t.email} type="email" bind:value={choice.email} hint={t.emailHint} autocomplete="off" />
      {#if toPerson}<p class="note">{invites.mail ? t.emailed : t.handOver}</p>{/if}
      <Field label={t.note} multiline bind:value={choice.note} hint={t.noteHint} />
    </fieldset>
    <div class="pair">
      {#if !toPerson}<Select label={t.uses} options={uses} bind:value={choice.uses} />{/if}
      <Select label={t.days} options={t.dayChoices} bind:value={choice.days} />
    </div>
    <Select label={t.plan} options={plans} bind:value={choice.plan} />
    <Checkbox label={t.early} checked={choice.early} onchange={(checked) => (choice.early = checked)} />
    {#if choice.early}
      <div class="pair">
        <Field label={t.cohort} bind:value={choice.cohort} hint={t.cohortHint} />
        <Field label={t.ends} bind:value={choice.ends} placeholder="YYYY-MM-DD" />
      </div>
    {/if}
    {#if offered !== "none"}
      <fieldset class="group">
        <legend class="legend">{t.addressLegend}</legend>
        {#if offered === "offered"}
          <Field
            label={t.address}
            bind:value={choice.address}
            hint={addressHint}
            error={refused ? current?.message : undefined}
            autocomplete="off"
            autocapitalize="none"
            spellcheck="false"
            maxlength={63}
            oninput={() => (choice.addressTyped = true)}
          />
        {:else if offered === "not_in_plan"}
          <p class="note">{t.addressNotInPlan(planName)}</p>
        {:else}
          <p class="note">{t.addressMany}</p>
        {/if}
      </fieldset>
    {/if}
    <fieldset class="group">
      <legend class="legend">{t.offers}</legend>
      <p class="note">{t.offersHint}</p>
      {#each choice.offers as offer, index (index)}
        <div class="offer">
          <Field label={t.offerPercent(index + 1)} type="number" width="fit" bind:value={offer.percent} />
          <Select label={t.offerDuration(index + 1)} options={durations} bind:value={offer.duration} />
          {#if offer.duration === "repeating"}
            <Field label={t.offerMonths(index + 1)} type="number" width="fit" bind:value={offer.months} />
          {/if}
          <Button emphasis="quiet" onclick={() => choice.offers.splice(index, 1)}>{t.removeOffer(index + 1)}</Button>
        </div>
      {/each}
      {#if choice.offers.length < OFFERS_MAX}
        <div class="actions"><Button onclick={() => choice.offers.push(blankOffer())}>{t.addOffer}</Button></div>
      {/if}
    </fieldset>
    <div class="actions">
      <Button busy={busy === "preview"} onclick={() => onpreview?.(chosen())}>{t.preview}</Button>
      <Button tone="accent" emphasis="solid" type="submit" busy={busy === "make"}>{toPerson ? t.send : t.submit}</Button>
    </div>
  </form>
</Card>

<style>
  .form {
    display: grid;
    gap: var(--cl-space-s);
  }

  .group {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
    padding: var(--cl-space-xs) 0 0;
    border: none;
    border-block-start: var(--cl-line-thin) solid var(--cl-color-border-default);
  }

  .legend {
    padding: 0;
    font: var(--cl-type-label);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 22ch), 1fr));
    gap: var(--cl-space-s);
  }

  .offer {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--cl-space-xs);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
  }
</style>
