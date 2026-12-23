<!-- Offers: what Home offers once the account is in (ADR 0020), never required: a passkey while none signs the person in (on the account page's Passkeys, where a signed-in person adds one after confirming their password; never to the built-in account, which has none), and, once, making the same login on the suite's other apps through the sign-in issuer the hub trusts, with exactly what it would send. -->
<script lang="ts">
  import type { ProfileAnswer, PropagationAnswer } from "../../../api/generated/identity.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import { content } from "./content.ts";

  interface Props {
    profile?: ProfileAnswer;
    /** Signed in as the hub's built-in account: it has no passkeys to offer. */
    builtin?: boolean;
    propagation?: PropagationAnswer;
    /** An answer to the offer is being kept. */
    answering?: boolean;
    onpropagate?: (answer: "yes" | "no") => void;
  }

  let { profile, builtin = false, propagation, answering = false, onpropagate }: Props = $props();

  const t = content.offers;
  const fields = $derived((propagation?.sends ?? []).map((sent) => ({ label: t.propagate.fields[sent.field] ?? sent.field, detail: sent.value })));
</script>

{#if propagation?.offered && propagation.issuer}
  <Reveal>
    <Card title={t.propagate.title} emphasis="raised">
      <p class="muted">{t.propagate.body(propagation.issuer.url)}</p>
      <dl class="sends">
        {#each fields as field (field.label)}
          <div class="sent"><dt>{field.label}</dt><dd>{field.detail}</dd></div>
        {/each}
      </dl>
      <div class="actions">
        <Button tone="accent" busy={answering} onclick={() => onpropagate?.("yes")}>{t.propagate.yes}</Button>
        <Button disabled={answering} onclick={() => onpropagate?.("no")}>{t.propagate.no}</Button>
      </div>
    </Card>
  </Reveal>
{:else if propagation?.answer}
  <Notice tone="success" title={t.propagate.answered[propagation.answer] ?? ""} />
{/if}

{#if profile && profile.passkeys === 0 && !builtin}
  <Notice tone="info" title={t.passkey.title}>
    {t.passkey.body}
    {#snippet next()}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own account page, where a passkey is made -->
      <a href={t.passkey.path} data-sveltekit-reload>{t.passkey.action}</a>
    {/snippet}
  </Notice>
{/if}

<style>
  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .sends {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: var(--cl-space-s) 0 0;
  }

  .sent {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }

  .sent dt {
    min-inline-size: 12ch;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-label);
  }

  .sent dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
    margin-block-start: var(--cl-space-s);
  }
</style>
