<!-- StepsField: a how-to's steps in order, each a group: what to do, how, an optional picture of the site's, and an optional part of the how-to's video (from and to, in seconds). Add, remove and move a step. Each step's problem from the hub's last check is shown at its field. Draws only. -->
<script lang="ts">
  import type { ContentPreview, Step } from "../../../../../api/generated/content.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import { words as t } from "./content.ts";
  import { problemAt } from "./state.ts";

  interface Props {
    steps: Step[];
    pictures: string[];
    preview?: ContentPreview;
    disabled?: boolean;
  }

  let { steps = $bindable([]), pictures, preview, disabled = false }: Props = $props();

  const options = $derived([{ value: "", label: t.form.none }, ...pictures.map((name) => ({ value: name, label: name }))]);
  const at = (n: number, field: string) => problemAt(preview, `steps.${n + 1}.${field}`);
  const number = (text: string | number | null | undefined): number | null => {
    if (text === null || text === undefined || String(text).trim() === "") return null;
    const value = Number(text);
    return Number.isFinite(value) && value >= 0 ? Math.floor(value) : null;
  };

  function add() {
    steps = [...steps, { title: "", text: "", image: null, start: null, end: null }];
  }

  function remove(n: number) {
    steps = steps.filter((_, index) => index !== n);
  }

  function move(n: number, by: -1 | 1) {
    const next = [...steps];
    const [step] = next.splice(n, 1);
    if (step) next.splice(n + by, 0, step);
    steps = next;
  }
</script>

<ol class="steps">
  {#each steps as step, n (n)}
    <li>
      <fieldset class="step" {disabled}>
        <legend>{t.form.step.legend(n + 1)}</legend>
        <Field label={t.form.step.title} bind:value={step.title} error={at(n, "title")} required />
        <Field label={t.form.step.text} multiline bind:value={step.text} error={at(n, "text")} required />
        <Select
          label={t.form.step.image}
          {options}
          value={step.image ?? ""}
          onchange={(event) => (step.image = (event.currentTarget as HTMLSelectElement).value || null)}
          error={at(n, "image")}
        />
        <div class="part">
          <Field label={t.form.step.start} type="number" width="fit" min="0" value={step.start} oninput={(event) => (step.start = number((event.currentTarget as HTMLInputElement).value))} error={at(n, "start")} />
          <Field label={t.form.step.end} type="number" width="fit" min="0" value={step.end} oninput={(event) => (step.end = number((event.currentTarget as HTMLInputElement).value))} error={at(n, "end")} />
        </div>
        <div class="moves">
          <Button emphasis="quiet" disabled={disabled || n === 0} onclick={() => move(n, -1)}>{t.form.step.up(n + 1)}</Button>
          <Button emphasis="quiet" disabled={disabled || n === steps.length - 1} onclick={() => move(n, 1)}>{t.form.step.down(n + 1)}</Button>
          <Button emphasis="quiet" tone="danger" disabled={disabled || steps.length === 1} onclick={() => remove(n)}>{t.form.step.remove(n + 1)}</Button>
        </div>
      </fieldset>
    </li>
  {/each}
</ol>
<Button {disabled} onclick={add}>{t.form.step.add}</Button>

<style>
  .steps {
    display: grid;
    gap: var(--cl-space-s);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .step {
    display: grid;
    gap: var(--cl-space-xs);
    min-inline-size: 0;
    margin: 0;
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
  }

  legend {
    padding-inline: var(--cl-space-3xs);
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
  }

  .part,
  .moves {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }
</style>
