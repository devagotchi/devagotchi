<!-- Field: a labelled text input, or a text area when multiline, with a count of its characters against a limit when it has one. Its variants are in Field.variants.ts. -->
<script lang="ts">
  import type { HTMLInputAttributes, HTMLTextareaAttributes } from "svelte/elements";
  import { charactersIn, meta, type FieldType, type FieldWidth } from "./Field.variants.ts";

  interface Props extends Omit<HTMLInputAttributes, "children" | "type" | "value" | "id"> {
    label: string;
    value?: string | number | null;
    hint?: string;
    error?: string;
    multiline?: boolean;
    type?: FieldType;
    width?: FieldWidth;
    /** The most characters it should hold: a count of them shows under the control. */
    limit?: number;
    /** The count's words, from the screen's content.ts: how many it holds of its limit. */
    count?: (length: number, limit: number) => string;
  }

  let {
    label,
    value = $bindable(""),
    hint,
    error,
    multiline = false,
    type = "text",
    width = meta.variants.width.default,
    required = false,
    disabled = false,
    limit,
    count = (length: number, most: number) => `${length} / ${most}`,
    "aria-describedby": describedBy,
    ...rest
  }: Props = $props();

  // One id per field, so the label, hint and error find their control however many fields a screen has.
  const id = $props.id();
  const hintId = `${id}-hint`;
  const errorId = `${id}-error`;
  const countId = `${id}-count`;
  const length = $derived(charactersIn(value));
  const over = $derived(limit !== undefined && length > limit);
  const describedby = $derived(
    [describedBy, hint ? hintId : undefined, limit !== undefined ? countId : undefined, error ? errorId : undefined].filter(Boolean).join(" ") ||
      undefined,
  );
</script>

<div class="field" data-width={width}>
  <label class="label" for={id}>{label}</label>
  {#if hint}
    <p class="hint" id={hintId}>{hint}</p>
  {/if}
  {#if multiline}
    <textarea
      {...rest as HTMLTextareaAttributes}
      {id}
      class="control"
      bind:value
      {required}
      {disabled}
      aria-invalid={error ? true : undefined}
      aria-describedby={describedby}
    ></textarea>
  {:else}
    <input
      {...rest}
      {id}
      {type}
      class="control"
      bind:value
      {required}
      {disabled}
      aria-invalid={error ? true : undefined}
      aria-describedby={describedby}
    />
  {/if}
  {#if limit !== undefined}
    <p class="count" id={countId} data-over={over ? "true" : undefined}>{count(length, limit)}</p>
  {/if}
  {#if error}
    <p class="error" id={errorId}>{error}</p>
  {/if}
</div>

<style>
  /* The label, then how to fill it in, then the control, then what is wrong with it. */
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-2xs);
  }

  .label {
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
  }

  .hint,
  .count,
  .error {
    margin: 0;
    font: var(--cl-type-small);
  }

  .hint,
  .count {
    color: var(--cl-color-fg-muted);
  }

  /* The count sits at the control's end, and turns to the danger colour past its limit. */
  .count {
    align-self: flex-end;
    font-variant-numeric: tabular-nums;
  }

  .count[data-over="true"] {
    color: var(--cl-color-danger-fg);
  }

  .error {
    color: var(--cl-color-danger-fg);
  }

  /* Its corners, edge and well are the family's (tokens/recipe/family.<name>.tokens.json, field.*):
     a shallow well in flat vector, a hard inset in retro, a carved pair in neumorphic. Its fill
     stays the surface's in every family, so what is typed always reads. */
  .control {
    min-block-size: var(--cl-size-target);
    padding-block: var(--cl-space-3xs);
    padding-inline: var(--cl-space-xs);
    border: var(--cl-field-edge-width) solid var(--cl-color-border-default);
    border-radius: var(--cl-field-radius);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    font: var(--cl-type-body);
    box-shadow: var(--cl-field-shadow);
  }

  .control:focus-visible {
    border-color: var(--cl-color-border-focus);
  }

  textarea.control {
    resize: vertical;
  }

  .control[aria-invalid="true"] {
    border-color: var(--cl-color-danger-fg);
  }

  .control:disabled {
    background: var(--cl-color-bg-soft);
    cursor: not-allowed;
    opacity: var(--cl-opacity-disabled);
  }

  .field[data-width="fill"] .control {
    inline-size: 100%;
  }

  .field[data-width="fit"] {
    display: inline-flex;
  }

  .field[data-width="fit"] .control {
    inline-size: auto;
    max-inline-size: 100%;
  }
</style>
