<!-- Checkbox: chooses one thing before what it belongs to is sent. A native checkbox inside its label, so the box and the words are one target; it is named by its words alone and its hint, under them, is its description. The tick is the browser's own, in the action colour, so it follows every scheme and forced colours. What it is for is in Checkbox.variants.ts. -->
<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";
  import { meta, type CheckboxWords } from "./Checkbox.variants.ts";

  interface Props extends Omit<HTMLInputAttributes, "children" | "type" | "checked" | "onchange" | "id"> {
    /** What ticking it chooses, in a few words. */
    label: string;
    checked?: boolean;
    /** Some of what it stands for are ticked and some not (a select-all box): it shows a dash and says mixed. */
    indeterminate?: boolean;
    hint?: string;
    words?: CheckboxWords;
    onchange?: (checked: boolean) => void;
  }

  let {
    label,
    checked = $bindable(false),
    indeterminate = $bindable(false),
    hint,
    words = meta.variants.words.default,
    disabled = false,
    onchange,
    "aria-describedby": describedBy,
    ...rest
  }: Props = $props();

  // One id per checkbox, so its hint finds it however many a screen has.
  const id = $props.id();
  const labelId = `${id}-label`;
  const hintId = `${id}-hint`;
  const describedby = $derived([describedBy, hint ? hintId : undefined].filter(Boolean).join(" ") || undefined);
</script>

<label class="checkbox" for={id} data-disabled={disabled || undefined} data-words={words}>
  <input
    {...rest}
    {id}
    type="checkbox"
    class="box"
    bind:checked
    bind:indeterminate
    {disabled}
    aria-labelledby={labelId}
    aria-describedby={describedby}
    onchange={(event) => onchange?.(event.currentTarget.checked)}
  />
  <span class="words">
    <span class="label" id={labelId}>{label}</span>
    {#if hint}
      <span class="hint" id={hintId}>{hint}</span>
    {/if}
  </span>
</label>

<style>
  /* The whole row is the target: the box, then its words and what they mean, at least 48 dp high. */
  .checkbox {
    display: flex;
    gap: var(--cl-space-xs);
    align-items: flex-start;
    min-block-size: var(--cl-size-target);
    padding-block: var(--cl-space-2xs);
    color: var(--cl-color-fg-default);
    cursor: pointer;
  }

  .checkbox[data-disabled] {
    cursor: not-allowed;
    opacity: var(--cl-opacity-disabled);
  }

  /* The browser draws the box and its tick, in the action colour; the focus ring is the page's. */
  .box {
    flex: none;
    inline-size: var(--cl-size-icon);
    block-size: var(--cl-size-icon);
    margin: var(--cl-space-3xs) 0 0;
    accent-color: var(--cl-color-action-fill);
    cursor: inherit;
  }

  .words {
    display: grid;
    gap: var(--cl-space-3xs);
    min-inline-size: 0;
  }

  .label {
    font: var(--cl-type-label);
    overflow-wrap: anywhere;
  }

  .hint {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .checkbox[data-words="shown"] .words {
    position: static;
  }

  /* Its words are still its name, read by screen readers, but not seen: a box in a table's row,
     whose row says what it chooses. The box keeps its whole 48 dp target. */
  .checkbox[data-words="hidden"] {
    position: relative;
    min-inline-size: var(--cl-size-target);
  }

  .checkbox[data-words="hidden"] .words {
    position: absolute;
    inline-size: 1ch;
    block-size: 1ch;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
