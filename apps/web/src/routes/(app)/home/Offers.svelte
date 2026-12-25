<!-- Offers: what Home offers once the account is in (ADR 0020), never required: a passkey while none signs the person in (on the account page's Passkeys, where any signed-in account, the built-in one too, adds one after a fresh sign-in or confirming its password), and, once, making the same login on the suite's other apps through the sign-in issuer the hub trusts, with exactly what it would send. -->
<script lang="ts">
  import type { ProfileAnswer, PropagationAnswer } from "../../../api/generated/identity.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import { content } from "./content.ts";

  interface Props {
    profile?: ProfileAnswer;
    propagation?: PropagationAnswer;
    /** An answer to the offer is being kept. */
    answering?: boolean;
    onpropagate?: (answer: "yes" | "no") => void;
    /** Goes to a page of the hub's own (its account page, where a passkey is made). */
    onpage?: (path: string) => void;
  }

  let { profile, propagation, answering = false, onpropagate, onpage }: Props = $props();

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

{#if profile && profile.passkeys === 0}
  <Notice tone="info" title={t.passkey.title}>
    {t.passkey.body}
    {#snippet next()}
      <Button tone="accent" onclick={() => onpage?.(t.passkey.path)}>{t.passkey.action}</Button>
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
