<!-- Specimen: one visual family drawn whole, for the Foundations stories: a glass header over the section's backdrop, every surface recipe, every preset, the cards, every button in every state, the fields, the badges and a toast. It sets only data-family and data-backdrop on its section: everything inside is drawn by the recipe tier, so what this shows is what any screen in that family gets. -->
<script lang="ts">
  import { Check, Pencil, Rocket, Trash2, X } from "@lucide/svelte";
  import Badge from "../primitives/Badge/Badge.svelte";
  import Button from "../primitives/Button/Button.svelte";
  import Card from "../primitives/Card/Card.svelte";
  import Field from "../primitives/Field/Field.svelte";
  import { presets, surfaces, type BackdropName, type FamilyName } from "../tokens/build/recipes.ts";
  import { families } from "../tokens/build/recipes.ts";
  import { specimen as t } from "./specimen.ts";

  interface Props {
    family: FamilyName;
    backdrop: BackdropName;
    /** Its heading, when a story draws one family more than once (each region needs its own name). */
    title?: string;
    /** Leave out the parts a story does not need (a side-by-side story draws two specimens). */
    parts?: Array<"header" | "surfaces" | "presets" | "cards" | "buttons" | "fields" | "badges" | "toast">;
  }

  let { family, backdrop, title, parts = ["header", "surfaces", "presets", "cards", "buttons", "fields", "badges", "toast"] }: Props = $props();

  const about = $derived(families.find((f) => f.name === family));
  const id = $props.id();
  const icons = { Approve: Check, Edit: Pencil, Dismiss: X, Revoke: Trash2, "Get started": Rocket } as const;
  const has = (part: NonNullable<Props["parts"]>[number]) => parts.includes(part);
</script>

<section class="specimen" data-family={family} data-backdrop={backdrop} aria-labelledby="{id}-title">
  {#if has("header")}
    <header class="top" data-surface="glass">
      <span class="mark" data-surface="brand" aria-hidden="true">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="4" y="4" width="16" height="16" rx="5"></rect><circle cx="9.5" cy="11" r="1"></circle><circle cx="14.5" cy="11" r="1"></circle><path d="M9.5 15c1.5 1.2 3.5 1.2 5 0"></path></svg>
      </span>
      <nav class="links" aria-label="{about?.label} navigation">
        {#each t.nav as link, i (link)}
          <a class="link" href="#{id}-title" aria-current={i === 0 ? "page" : undefined}>{link}</a>
        {/each}
      </nav>
      <Button tone="accent" emphasis="solid" icon={Rocket}>{t.action}</Button>
    </header>
  {/if}

  <div class="body">
    <hgroup class="intro">
      <p data-text="eyebrow">Family</p>
      <h2 class="title" id="{id}-title">{title ?? about?.label}</h2>
      <p class="about">{about?.about}</p>
    </hgroup>

    {#if has("surfaces")}
      <h3 class="part">{t.heading.surfaces}</h3>
      <div class="tiles">
        {#each surfaces as surface (surface.name)}
          <div class="tile" data-surface={surface.name}>
            <span data-text="eyebrow">Surface</span>
            <strong data-text="title">{surface.name}</strong>
            <span data-text="body">{surface.about}</span>
          </div>
        {/each}
      </div>
    {/if}

    {#if has("presets")}
      <h3 class="part">{t.heading.presets}</h3>
      <div class="tiles">
        {#each presets as preset (preset.name)}
          <div class="tile" data-depth={preset.name}>
            <span data-text="eyebrow">Preset</span>
            <strong data-text="title">{preset.name}</strong>
            <span data-text="body">{preset.about}</span>
          </div>
        {/each}
      </div>
    {/if}

    {#if has("cards")}
      <h3 class="part">{t.heading.cards}</h3>
      <div class="cards">
        <Card title={t.card.flat.title} description={t.card.flat.description} headingLevel={4}>
          {#snippet actions()}<Button emphasis="outline">{t.card.flat.open}</Button>{/snippet}
          <p data-text="body"><Badge tone="success">Online</Badge> {t.card.flat.body}</p>
        </Card>
        <Card title={t.card.raised.title} description={t.card.raised.description} emphasis="raised" headingLevel={4}>
          {#snippet actions()}
            <Button emphasis="quiet">{t.card.raised.later}</Button>
            <Button tone="accent" emphasis="solid" icon={Rocket}>{t.card.raised.ship}</Button>
          {/snippet}
          <p data-text="body">{t.card.raised.body}</p>
        </Card>
      </div>
    {/if}

    {#if has("buttons")}
      <h3 class="part">{t.heading.buttons}</h3>
      <div class="states">
        {#each Object.entries(t.states) as [state, label] (state)}
          <div class="state">
            <span class="state-name">{label}</span>
            <div class="row">
              {#each t.buttonRow as b (b.label)}
                <Button
                  tone={b.tone}
                  emphasis={b.emphasis}
                  icon={icons[b.label]}
                  state={state === "lit" || state === "pressed" ? state : undefined}
                  disabled={state === "disabled"}
                  busy={state === "busy"}>{b.label}</Button
                >
              {/each}
            </div>
          </div>
        {/each}
      </div>
    {/if}

    {#if has("fields")}
      <h3 class="part">{t.heading.fields}</h3>
      <div class="fields">
        <Field label={t.fields.name.label} value={t.fields.name.value} />
        <Field label={t.fields.hint.label} hint={t.fields.hint.hint} value={t.fields.hint.value} />
        <Field label={t.fields.invalid.label} value={t.fields.invalid.value} error={t.fields.invalid.error} />
        <Field label={t.fields.disabled.label} value={t.fields.disabled.value} disabled />
      </div>
    {/if}

    {#if has("badges")}
      <h3 class="part">{t.heading.badges}</h3>
      <p class="row">
        {#each t.badgeRow as badge (badge.label)}<Badge tone={badge.tone}>{badge.label}</Badge>{/each}
      </p>
    {/if}

    {#if has("toast")}
      <div class="toast" data-surface="glass" role="status">
        <span class="toast-words">{t.toast.words}</span>
        <Button emphasis="quiet">{t.toast.undo}</Button>
      </div>
    {/if}
  </div>
</section>

<style>
  /* Placement only: every look is the recipe tier's. */
  .specimen {
    display: grid;
    align-content: start;
    min-inline-size: 0;
    overflow: clip;
  }

  .top {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
    margin: var(--cl-space-xs);
    padding: var(--cl-space-2xs) var(--cl-space-xs);
  }

  .mark {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: var(--cl-size-target);
    block-size: var(--cl-size-target);
  }

  .mark svg {
    inline-size: 60%;
    block-size: 60%;
  }

  .links {
    display: flex;
    flex: 1 1 auto;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }

  .link {
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
    text-decoration: none;
  }

  .link[aria-current="page"] {
    color: var(--cl-color-accent-fg);
    text-decoration: underline;
    text-underline-offset: var(--cl-space-3xs);
  }

  .body {
    display: grid;
    gap: var(--cl-space-s);
    padding: var(--cl-space-s);
  }

  .intro {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
  }

  .title {
    margin: 0;
    font: var(--cl-type-heading);
    text-shadow: var(--cl-text-depth-heading);
  }

  .about {
    margin: 0;
  }

  .part {
    margin: 0;
    font: var(--cl-type-title);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 22ch), 1fr));
    gap: var(--cl-space-s);
  }

  .tile {
    display: grid;
    gap: var(--cl-space-3xs);
    align-content: start;
    padding: var(--cl-space-s);
  }

  .cards,
  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 30ch), 1fr));
    gap: var(--cl-space-s);
  }

  .states {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .state {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .state-name {
    font: var(--cl-type-small);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
    margin: 0;
  }

  .toast {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
    justify-content: space-between;
    max-inline-size: 48ch;
    padding: var(--cl-space-xs) var(--cl-space-s);
  }
</style>
