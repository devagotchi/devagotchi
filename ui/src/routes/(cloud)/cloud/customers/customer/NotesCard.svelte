<!-- NotesCard: the staff's notes about a customer, the newest first, each with its author and time (tenancy_customer_get); staff who manage customers add one (tenancy_note_add) and delete their own (tenancy_note_delete). The customer never sees them. Draws only. -->
<script lang="ts">
  import type { StaffNote } from "../../../../../api/generated/tenancy.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import { content as t } from "./content.ts";
  import type { Busy } from "./state.ts";

  interface Props {
    notes: StaffNote[];
    /** Whether the viewer writes notes (`customers:manage`). */
    canWrite: boolean;
    busy?: Busy;
    onnote?: (text: string) => void;
    ondelete?: (note: string) => void;
  }

  let { notes, canWrite, busy, onnote, ondelete }: Props = $props();

  let text = $state("");
  const adding = $derived(busy === "note");

  function add(event: SubmitEvent) {
    event.preventDefault();
    const typed = text.trim();
    if (typed === "") return;
    onnote?.(typed);
    text = "";
  }
</script>

<Card title={t.notes.title} description={t.notes.description}>
  <List items={notes} key={(note) => note.id} label={t.notes.label}>
    {#snippet item(note)}
      <span class="row">
        <span class="text">{note.text}</span>
        <span class="foot">
          <span class="note">{t.notes.by(note.author_name ?? note.author, t.time(note.at))}</span>
          {#if note.own && canWrite}
            <Button emphasis="quiet" tone="danger" busy={busy === `delete:${note.id}`} aria-label={t.notes.deleteLabel(t.time(note.at))} onclick={() => ondelete?.(note.id)}>{t.notes.delete}</Button>
          {/if}
        </span>
      </span>
    {/snippet}
    {#snippet empty()}<p class="note">{t.notes.empty}</p>{/snippet}
  </List>
  {#if canWrite}
    <form class="form" onsubmit={add}>
      <Field label={t.notes.field} hint={t.notes.hint} multiline bind:value={text} autocomplete="off" />
      <div><Button type="submit" busy={adding} disabled={text.trim() === ""}>{adding ? t.notes.adding : t.notes.add}</Button></div>
    </form>
  {/if}
</Card>

<style>
  .row {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .text {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }

  .foot {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
    align-items: center;
    justify-content: space-between;
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .form {
    display: grid;
    gap: var(--cl-space-xs);
    margin-block-start: var(--cl-space-s);
  }
</style>
