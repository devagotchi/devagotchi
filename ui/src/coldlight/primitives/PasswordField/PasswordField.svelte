<!-- PasswordField: a labelled password input that shows or hides what was typed, and, for a new password, how strong it is as it is typed. The hub decides on submit (engine/hub/src/identity/accounts/passwords/model.rs); `strength` here mirrors its rules so the meter agrees. Its variants are in PasswordField.variants.ts. -->
<script module lang="ts">
  /** Passwords people choose most: never strong, whatever their length (the hub's list). */
  const COMMON = new Set([
    "password", "password1", "password123", "passw0rd", "qwerty", "qwertyuiop", "qwerty123", "letmein",
    "welcome", "welcome1", "iloveyou", "admin", "admin123", "administrator", "changeme", "trustno1",
    "monkey", "dragon", "football", "baseball", "sunshine", "princess", "starwars", "whatever", "abc123",
    "123123", "111111", "000000", "1q2w3e4r", "1qaz2wsx", "zaq12wsx", "superman", "batman", "master",
    "secret", "default", "root", "toor",
  ]);

  /** One character over and over, or a run up or down (12345678, abcdefgh). */
  function repeatedOrRun(text: string): boolean {
    if (text.length < 3) return false;
    const codes = [...text].map((c) => c.charCodeAt(0));
    const same = codes.every((c) => c === codes[0]);
    const up = codes.every((c, i) => i === 0 || c === (codes[i - 1] ?? 0) + 1);
    const down = codes.every((c, i) => i === 0 || c === (codes[i - 1] ?? 0) - 1);
    return same || up || down;
  }

  /** How strong `password` is, 0 (the hub refuses it) to 4, by the hub's own rules: at least `min`
   * characters, not a common password, not a run, nothing the hub knows of the person (`known`). */
  export function strength(password: string, min: number, known: readonly string[] = []): number {
    const chars = [...password].length;
    if (chars < min) return 0;
    const lower = password.toLowerCase();
    const folded = [...lower].filter((c) => /[\p{L}\p{N}]/u.test(c)).join("");
    const stripped = folded.replace(/[0-9]+$/, "");
    if (COMMON.has(lower) || COMMON.has(folded) || COMMON.has(stripped)) return 0;
    if (repeatedOrRun(lower)) return 0;
    for (const word of known) {
      const name = word.trim().toLowerCase().split("@")[0] ?? "";
      if ([...name].length >= 3 && lower.includes(name)) return 0;
    }
    const kinds = [/\p{Ll}/u, /\p{Lu}/u, /[0-9]/, /[^\p{L}\p{N}]/u].filter((kind) => kind.test(password)).length;
    if (chars >= 20) return 4;
    if (chars >= 15) return kinds >= 2 ? 4 : 3;
    if (chars >= 12) return kinds >= 3 ? 3 : 2;
    return kinds >= 3 ? 2 : 1;
  }
</script>

<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";
  import { meta, type PasswordPurpose, type PasswordWords } from "./PasswordField.variants.ts";

  interface Props extends Omit<HTMLInputAttributes, "children" | "type" | "value" | "id"> {
    label: string;
    value?: string;
    words: PasswordWords;
    min?: number;
    known?: string[];
    hint?: string;
    error?: string;
    purpose?: PasswordPurpose;
  }

  let {
    label,
    value = $bindable(""),
    words,
    min = 8,
    known = [],
    hint,
    error,
    purpose = meta.variants.purpose.default,
    required = false,
    disabled = false,
    ...rest
  }: Props = $props();

  const id = $props.id();
  const hintId = `${id}-hint`;
  const errorId = `${id}-error`;
  const meterId = `${id}-strength`;
  let shown = $state(false);

  const score = $derived(strength(value, min, known));
  const measuring = $derived(purpose === "new" && value.length > 0);
  const describedby = $derived(
    [hint ? hintId : undefined, measuring ? meterId : undefined, error ? errorId : undefined].filter(Boolean).join(" ") ||
      undefined,
  );
</script>

<div class="password" data-purpose={purpose}>
  <label class="label" for={id}>{label}</label>
  {#if hint}
    <p class="hint" id={hintId}>{hint}</p>
  {/if}
  <div class="row">
    <input
      {...rest}
      {id}
      class="control"
      type={shown ? "text" : "password"}
      autocomplete={purpose === "new" ? "new-password" : "current-password"}
      spellcheck="false"
      autocapitalize="none"
      bind:value
      {required}
      {disabled}
      aria-invalid={error ? true : undefined}
      aria-describedby={describedby}
    />
    <button
      class="toggle"
      type="button"
      aria-controls={id}
      aria-pressed={shown}
      {disabled}
      onclick={() => (shown = !shown)}>{shown ? words.hide : words.show}</button
    >
  </div>
  {#if measuring}
    <div class="strength" id={meterId} data-score={score}>
      <div
        class="bar"
        role="meter"
        aria-label={words.strength}
        aria-valuemin={0}
        aria-valuemax={4}
        aria-valuenow={score}
        aria-valuetext={words.levels[score]}
      >
        {#each [1, 2, 3, 4] as step (step)}
          <span class="step" class:on={score >= step}></span>
        {/each}
      </div>
      <span class="level">{words.strength}: {words.levels[score]}</span>
    </div>
  {/if}
  {#if error}
    <p class="error" id={errorId}>{error}</p>
  {/if}
</div>

<style>
  .password {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-2xs);
  }

  .label {
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
  }

  .hint,
  .error,
  .level {
    margin: 0;
    font: var(--cl-type-small);
  }

  .hint,
  .level {
    color: var(--cl-color-fg-muted);
  }

  .error {
    color: var(--cl-color-danger-fg);
  }

  /* The input takes the line; the show/hide button sits at its end, as tall as it. */
  .row {
    display: flex;
    gap: var(--cl-space-3xs);
  }

  /* Its corners, edge and well are the family's field recipe (field.*), as Field's are. */
  .control {
    flex: 1 1 auto;
    min-inline-size: 0;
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

  .control[aria-invalid="true"] {
    border-color: var(--cl-color-danger-fg);
  }

  .toggle {
    min-block-size: var(--cl-size-target);
    min-inline-size: var(--cl-size-target);
    padding-inline: var(--cl-space-xs);
    border: var(--cl-control-edge-width) solid var(--cl-color-border-default);
    border-radius: var(--cl-control-radius);
    background: var(--cl-color-bg-soft);
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
    cursor: pointer;
  }

  .toggle[aria-pressed="true"] {
    border-color: var(--cl-color-accent-fg);
  }

  .control:disabled,
  .toggle:disabled {
    cursor: not-allowed;
    opacity: var(--cl-opacity-disabled);
  }

  .strength {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-2xs);
  }

  /* Four steps that fill as the password grows stronger; the level is written beside them. */
  .bar {
    display: flex;
    gap: var(--cl-space-3xs);
  }

  .step {
    inline-size: var(--cl-space-l);
    block-size: var(--cl-space-3xs);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-border-default);
    transition: background-color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .strength[data-score="1"] .step.on,
  .strength[data-score="2"] .step.on {
    background: var(--cl-color-warning-fg);
  }

  .strength[data-score="3"] .step.on,
  .strength[data-score="4"] .step.on {
    background: var(--cl-color-success-fg);
  }

  .password[data-purpose="current"] .control,
  .password[data-purpose="new"] .control {
    inline-size: 100%;
  }
</style>
