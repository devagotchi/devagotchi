<!-- AnswerForm: the answer to one waiting request, under it: the words, whether they go to the visitor by email (only offered when the service sends mail), Answer, and Close without answering. Holds what is typed until it is sent; draws only, RequestsView passes the presses on. -->
<script lang="ts">
  import type { ExpertRequest } from "../../../../../api/generated/feedback.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Checkbox from "#coldlight/primitives/Checkbox/Checkbox.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import { content as t } from "./content.ts";
  import type { Draft } from "./state.ts";

  interface Props {
    request: ExpertRequest;
    /** Whether the service sends mail now. */
    mail: boolean;
    /** This request's change is on its way. */
    busy?: boolean;
    onanswer?: (id: string, draft: Draft) => void;
    onclose?: (id: string) => void;
  }

  let { request, mail, busy = false, onanswer, onclose }: Props = $props();

  let reply = $state("");
  let byMail = $state(true);

  function answer(event: SubmitEvent) {
    event.preventDefault();
    onanswer?.(request.id, { reply, mail: mail && byMail });
  }
</script>

<form class="answer" onsubmit={answer}>
  <Field label={t.answer.label} hint={t.answer.hint} multiline bind:value={reply} maxlength={4000} required />
  {#if mail}
    <Checkbox label={t.answer.byMail} hint={t.answer.byMailHint} checked={byMail} onchange={(checked) => (byMail = checked)} />
  {:else}
    <p class="note">{t.answer.noMail}</p>
  {/if}
  <div class="actions">
    <Button tone="accent" emphasis="solid" type="submit" {busy} aria-label={t.answer.submitLabel(request.name)}>{t.answer.submit}</Button>
    <Button disabled={busy} aria-label={t.answer.closeLabel(request.name)} onclick={() => onclose?.(request.id)}>{t.answer.close}</Button>
  </div>
</form>

<style>
  .answer {
    display: grid;
    gap: var(--cl-space-s);
    margin-block-start: var(--cl-space-s);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }
</style>
