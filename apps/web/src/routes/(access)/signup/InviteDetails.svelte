<!-- InviteDetails: what a live invite gives its person (POA&M 316), as the engine wrote it from its plan, grant and the site's words: who it is for, what they receive (the friendly address their space gets among it, POA&M 322), the team's note and the offers it carries; and when that address can no longer be theirs, that it cannot. Draws only. -->
<script lang="ts">
  import type { InviteCheck } from "../../../api/generated/identity.ts";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import { content as t } from "./content.ts";

  interface Props {
    check: InviteCheck;
  }

  let { check }: Props = $props();

  const receives = $derived(check.receives ?? []);
  const offers = $derived(check.offers ?? []);
</script>

<Notice tone="success" title={t.inviteLive}>
  {#if check.email}<p class="lead">{t.inviteFor(check.email)}</p>{/if}
  {#if check.note}<blockquote class="quote">{check.note}</blockquote>{/if}
  {#if receives.length > 0}
    <p class="label">{t.receives}</p>
    <List items={receives} key={(line) => line} label={t.receives} density="compact">
      {#snippet item(line)}{line}{/snippet}
    </List>
  {:else}
    {check.plan_name ? t.inviteGives(check.plan_name) : ""}
    {check.cohort ? t.inviteGrant(check.cohort) : ""}
  {/if}
  {#if offers.length > 0}
    <p class="label">{t.offers}</p>
    <List items={offers} key={(line) => line} label={t.offers} density="compact">
      {#snippet item(line)}{line}{/snippet}
    </List>
  {/if}
  {#if check.address && check.address_free === false}
    <p class="gone">{t.addressGone(check.address)}</p>
  {/if}
</Notice>

<style>
  .lead {
    margin: 0 0 var(--cl-space-xs);
  }

  .label {
    margin: var(--cl-space-xs) 0 0;
    font: var(--cl-type-label);
  }

  .gone {
    margin: var(--cl-space-xs) 0 0;
    overflow-wrap: anywhere;
  }

  .quote {
    margin: var(--cl-space-xs) 0;
    padding-inline-start: var(--cl-space-s);
    border-inline-start: var(--cl-line-thick) solid var(--cl-color-accent-fg);
    white-space: pre-line;
  }
</style>
