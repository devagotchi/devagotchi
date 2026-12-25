<!-- SecretField: a secret the run asks the operator for, by its reference (the engine's SecretAsk, vaultix://<project>/<environment>/<path>#<NAME>): what it is for, the reference it is kept under, when it was saved, and, on this computer's page only, the field they type it in. In a chat's frame there is no field: the value never passes through the chat. Draws only: the value goes up through onsave and is cleared at once. -->
<script lang="ts">
  import type { SecretAsk } from "../../api/generated/deploy.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import PasswordField from "#coldlight/primitives/PasswordField/PasswordField.svelte";
  import { content as t } from "./content.ts";

  interface Props {
    ask: SecretAsk;
    /** Where it is drawn: only this computer's page takes a value. */
    place: "chat" | "page";
    /** It may be typed now (its step waits for the operator, or the AI asked for it). */
    open?: boolean;
    /** Being saved. */
    busy?: boolean;
    onsave?: (reference: string, value: string) => void;
  }

  let { ask, place, open = true, busy = false, onsave }: Props = $props();
  let value = $state("");

  function save(event: SubmitEvent) {
    event.preventDefault();
    if (!value) return;
    const typed = value;
    value = "";
    onsave?.(ask.reference, typed);
  }

  function savedWhen(at: number): string {
    return new Date(at).toISOString().replace("T", " ").slice(0, 16) + " UTC";
  }
</script>

<section class="secret" data-secret={ask.name} aria-label={t.secret.title(ask.name)}>
  <p class="prompt">{ask.prompt}</p>
  <p class="quiet">{t.secret.kept(ask.reference)}</p>
  {#if ask.saved_at !== undefined && ask.saved_at !== null}
    <p class="saved">{t.secret.savedAt(savedWhen(ask.saved_at))}</p>
  {/if}
  {#if open && place === "page"}
    <form class="field" onsubmit={save}>
      <PasswordField label={t.secret.label} words={t.secret.words} purpose="current" bind:value autocomplete="off" />
      <Button type="submit" tone="accent" emphasis="solid" {busy} disabled={!value}>{t.secret.save}</Button>
    </form>
  {:else if open}
    <p class="quiet">{t.secret.onThePage}</p>
  {/if}
  <p class="quiet">{t.secret.vault}</p>
</section>

<style>
  .secret {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-2xs);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-xs);
    align-items: start;
  }

  .prompt,
  .saved {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .quiet {
    margin: 0;
    overflow-wrap: anywhere;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }
</style>
