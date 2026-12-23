<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { Check, Pencil, Rocket, Trash2, X } from "@lucide/svelte";
  import Button from "../primitives/Button/Button.svelte";
  import Card from "../primitives/Card/Card.svelte";
  import { families, presets } from "../tokens/build/recipes.ts";

  // The same elements the original ColdLight draws, in the same frames, so the two can be put side
  // by side and looked at (ADR 0012: absorbed, not re-invented; the operator, 2026-12-22: "taking
  // pride in your work"): buttons in each state, a glass pane over a backdrop, the depth presets, a
  // card, and an elevated card in every family.
  const { Story } = defineMeta({
    title: "Foundations/Compare with the original",
    parameters: { layout: "fullscreen", docs: { description: { component: "The elements compared with the original ColdLight, in matching frames." } } },
  });

  const buttons = [
    { tone: "accent", emphasis: "solid", label: "Approve", icon: Check },
    { tone: "neutral", emphasis: "outline", label: "Edit", icon: Pencil },
    { tone: "neutral", emphasis: "quiet", label: "Dismiss", icon: X },
    { tone: "danger", emphasis: "solid", label: "Revoke", icon: Trash2 },
  ] as const;
  const states = [
    ["rest", "At rest"],
    ["lit", "Lit (a pointer)"],
    ["pressed", "Pressed"],
    ["focus", "Keyboard focus"],
    ["disabled", "Disabled"],
  ] as const;
</script>

<Story name="Buttons in every state" asChild>
  <div class="frame" id="buttons">
    {#each states as [state, label] (state)}
      <div class="state">
        <span class="state-name">{label}</span>
        <div class="row">
          {#each buttons as b (b.label)}
            <Button tone={b.tone} emphasis={b.emphasis} icon={b.icon} state={state === "lit" || state === "pressed" || state === "focus" ? state : undefined} disabled={state === "disabled"}
              >{b.label}</Button
            >
          {/each}
        </div>
      </div>
    {/each}
  </div>
</Story>

<Story name="Glass over a backdrop" asChild>
  <div class="frame" id="glass">
    <section class="stage" data-family="glass" data-backdrop="grid" aria-label="Glass over the grid">
      <div class="pane" data-surface="glass">
        <h2 class="title">Over the grid</h2>
        <p class="muted">The words stay clear over the brightest point behind.</p>
        <a class="link" href="#top">See what changed</a>
      </div>
    </section>
  </div>
</Story>

<Story name="Depth presets in neumorphic" asChild>
  <div class="frame" id="depth">
    <div class="tiles" data-family="neuro">
      {#each presets as preset (preset.name)}
        <div class="tile" data-depth={preset.name}><strong class="name">{preset.name}</strong><span class="line">neuro {preset.name}</span></div>
      {/each}
    </div>
  </div>
</Story>

<Story name="Depth presets in flat vector" asChild>
  <div class="frame" id="depth-flat">
    <div class="tiles">
      {#each presets as preset (preset.name)}
        <div class="tile" data-depth={preset.name}><strong class="name">{preset.name}</strong><span class="line">flat {preset.name}</span></div>
      {/each}
    </div>
  </div>
</Story>

<Story name="A card" asChild>
  <div class="frame" id="card">
    <Card title="office-pc" description="Windows 11, online for 6 days" emphasis="raised" headingLevel={2}>
      <p class="body">Two agents are working on it.</p>
      <div class="row">
        <Button emphasis="outline">Open</Button>
        <Button tone="accent" emphasis="solid" icon={Rocket}>Ship it</Button>
      </div>
    </Card>
  </div>
</Story>

<Story name="A card in neumorphic" asChild>
  <div class="frame" id="card-neuro" data-family="neuro">
    <Card title="office-pc" description="Windows 11, online for 6 days" emphasis="raised" headingLevel={2}>
      <p class="body">Two agents are working on it.</p>
      <div class="row">
        <Button emphasis="outline">Open</Button>
        <Button tone="accent" emphasis="solid" icon={Rocket}>Ship it</Button>
      </div>
    </Card>
  </div>
</Story>

<Story name="An elevated card in every family" asChild>
  <div class="frame" id="families">
    <div class="tiles">
      {#each families as family (family.name)}
        <div class="cell" data-family={family.name} data-backdrop={family.needsBackdrop ? "grid" : "none"}>
          <div class="tile" data-depth="elevated">
            <span class="family">{family.label}</span>
            <strong class="name">Ready to ship</strong>
            <span class="line">Every check passed.</span>
          </div>
        </div>
      {/each}
    </div>
  </div>
</Story>

<style>
  .frame {
    display: grid;
    gap: var(--cl-space-s);
    max-inline-size: var(--cl-size-dialog);
    padding: var(--cl-space-m);
  }

  .state {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .state-name,
  .family {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
  }

  .stage {
    display: grid;
    place-items: center;
    min-block-size: var(--cl-size-chart-tall);
    padding: var(--cl-space-l);
  }

  .pane {
    display: grid;
    gap: var(--cl-space-2xs);
    max-inline-size: 30ch;
    padding: var(--cl-space-s);
  }

  .title {
    margin: 0;
    font: var(--cl-type-title);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .link {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 14ch), 1fr));
    gap: var(--cl-space-m);
    padding: var(--cl-space-2xs);
  }

  .tile {
    display: grid;
    gap: var(--cl-space-3xs);
    padding: var(--cl-space-s);
  }

  .cell {
    display: grid;
    padding: var(--cl-space-xs);
  }

  .name {
    font: var(--cl-type-label);
  }

  .line {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .body {
    margin: 0;
  }
</style>
