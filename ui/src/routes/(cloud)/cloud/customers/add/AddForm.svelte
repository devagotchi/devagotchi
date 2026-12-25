<!-- AddForm: adding a customer directly (POA&M 325): who they are (their email, and their first and last name as the plan chosen asks them of its customers: not shown when not asked, marked optional when only asked), what they receive (the plan, an early-adopter offer, the team's note, which starts as the site's words, and up to three offers, each a coupon's terms), the friendly address their space gets where the hub gives addresses and the plan includes one (proposed by the engine from their name and checked as staff type), and how long their welcome link works. Draws only: the page asks the engine. -->
<script lang="ts">
  import type { CustomerForm, InviteAddress, InviteAddressIn } from "../../../../../api/generated/tenancy.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Checkbox from "#coldlight/primitives/Checkbox/Checkbox.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import { content } from "./content.ts";
  import type { Ask } from "../../../../../api/generated/tenancy.ts";
  import { addressOffer, askedOf, askOf, blankCustomer, blankOffer, complete, fieldsOf, keptLabel, OFFERS_MAX, type AddressOffer, type CustomerChoice } from "./state.ts";

  interface Props {
    form: CustomerForm;
    busy?: boolean;
    /** The engine's latest answer about the address; undefined until it is asked. */
    address?: InviteAddress;
    /** What the form starts with, beside the site's note and the default days. */
    start?: Partial<CustomerChoice>;
    onadd?: (choice: CustomerChoice, offered: AddressOffer) => void;
    /** Their name, email, the plan or the address changed: ask the engine about the address. */
    onaddress?: (asked: InviteAddressIn) => void;
  }

  let { form, busy = false, address, start, onadd, onaddress }: Props = $props();

  const t = content.form;
  // The site's note and the default days to start with; the person's own words from then on.
  let choice = $state<CustomerChoice>(blankCustomer());
  let started = $state(false);
  $effect(() => {
    if (!started) {
      choice = { ...blankCustomer(form), ...start };
      started = true;
    }
  });
  const plans = $derived([{ value: "", label: t.defaultPlan }, ...form.plans.map((plan) => ({ value: plan.id, label: plan.name }))]);
  const days = $derived(form.days.map((n) => ({ value: String(n), label: t.dayLabel(n) })));
  const durations = Object.entries(t.durations).map(([value, label]) => ({ value, label }));

  const offered = $derived(addressOffer(form, choice));
  const planName = $derived((choice.plan ? form.plans.find((plan) => plan.id === choice.plan) : form.plans.find((plan) => plan.default))?.name ?? t.defaultPlan);
  // Their name, their email, the plan or the label typed changed: the engine is asked.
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
    choice.addressTyped && choice.address.trim() === "" ? t.addressEmpty : refused ? t.addressIntro(form.address_suffix ?? "") : (current?.message ?? t.addressChecking),
  );

  // Their names as the plan chosen asks them of its customers.
  const fields = $derived(fieldsOf(form, choice));
  const ready = $derived(complete(choice, fields));
  const label = (words: string, ask: Ask) => (ask === "required" ? words : t.optional(words));
  const needed = $derived.by(() => {
    const names = [fields.first_name === "required" ? t.names.first : "", fields.last_name === "required" ? t.names.last : ""].filter(Boolean);
    return names.length === 2 ? t.needed : names.length === 1 ? t.neededOne(names[0] ?? "") : t.neededEmail;
  });

  function add(event: SubmitEvent) {
    event.preventDefault();
    if (ready) onadd?.(askedOf(choice, fields), offered);
  }
</script>

<Card title={t.title}>
  <form class="form" onsubmit={add}>
    {#if fields.first_name !== "not_asked" || fields.last_name !== "not_asked"}
      <div class="pair">
        {#if fields.first_name !== "not_asked"}
          <Field label={label(t.first, fields.first_name)} bind:value={choice.first} autocomplete="off" required={fields.first_name === "required"} maxlength={64} />
        {/if}
        {#if fields.last_name !== "not_asked"}
          <Field label={label(t.last, fields.last_name)} bind:value={choice.last} autocomplete="off" required={fields.last_name === "required"} maxlength={64} />
        {/if}
      </div>
    {/if}
    <Field label={t.email} type="email" bind:value={choice.email} hint={t.emailHint} autocomplete="off" spellcheck="false" autocapitalize="none" required />
    <p class="note">{form.mail ? t.emailed : t.handOver}</p>
    <fieldset class="group">
      <legend class="legend">{t.gives}</legend>
      <Select label={t.plan} options={plans} bind:value={choice.plan} />
      <Checkbox label={t.early} checked={choice.early} onchange={(checked) => (choice.early = checked)} />
      {#if choice.early}
        <div class="pair">
          <Field label={t.cohort} bind:value={choice.cohort} hint={t.cohortHint} />
          <Field label={t.ends} bind:value={choice.ends} placeholder="YYYY-MM-DD" />
        </div>
      {/if}
      <Field label={t.note} multiline bind:value={choice.note} hint={t.noteHint} />
    </fieldset>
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
        {:else}
          <p class="note">{t.addressNotInPlan(planName)}</p>
        {/if}
      </fieldset>
    {/if}
    <fieldset class="group">
      <legend class="legend">{t.link}</legend>
      <Select label={t.days} options={days} bind:value={choice.days} />
      <p class="note">{t.linkHint}</p>
    </fieldset>
    {#if !ready}<p class="note">{needed}</p>{/if}
    <div class="actions">
      <Button tone="accent" emphasis="solid" type="submit" {busy} disabled={!ready}>{t.submit}</Button>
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
