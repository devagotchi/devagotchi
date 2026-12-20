<!-- ServiceView: the settings the service reads while it runs, a card per group (new accounts and their limits, passwords, machine updates, workflow links, visits, feedback), each saved on its own, all of it or nothing, and in force at once. A setting the hub's configuration pins is shown with where to change it, not offered. Then what is set when the service is deployed, and why. Staff see it without changing it. -->
<script lang="ts">
  import type { SettingsGroup, SettingView } from "../../../../../api/generated/settings.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import { content } from "../../content.ts";
  import type { ServiceSettingsState } from "../../state.ts";
  import { service as t } from "./content.ts";

  interface Props {
    view: ServiceSettingsState;
    onsave?: (group: string, values: Record<string, string>) => void;
    onretry?: () => void;
  }

  let { view, onsave, onretry }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view.answer : undefined);
  const canChange = $derived(shown?.can_change ?? false);
  const saving = $derived(view.kind === "shown" ? view.saving : undefined);

  /** What each field holds now, by group and key: the values in force, then what is typed (a
   * number field holds a number). */
  let edits = $state<Record<string, Record<string, string | number>>>({});
  $effect(() => {
    if (shown) {
      edits = Object.fromEntries(
        shown.groups.map((group) => [group.id, Object.fromEntries(group.settings.map((setting) => [setting.key, setting.value]))]),
      );
    }
  });

  const editable = (group: SettingsGroup) => canChange && group.settings.some((setting) => setting.pinned === null);

  function submit(event: SubmitEvent, group: SettingsGroup) {
    event.preventDefault();
    const values = Object.fromEntries(
      group.settings
        .filter((setting) => setting.pinned === null)
        .map((setting) => [setting.key, String(edits[group.id]?.[setting.key] ?? setting.value)]),
    );
    onsave?.(group.id, values);
  }

  function hint(setting: SettingView): string {
    const parts: string[] = [];
    if (setting.kind.kind === "number") parts.push(t.range(setting.kind.unit, setting.kind.min, setting.kind.max));
    parts.push(setting.help);
    if (setting.kind.kind === "text") parts.push(setting.kind.empty);
    if (setting.pinned) parts.push(setting.pinned);
    return parts.join(" ");
  }

  function setSwitch(group: string, key: string, on: boolean) {
    const values = edits[group];
    if (values) values[key] = on ? "on" : "off";
  }
</script>

<div class="service">
  <header>
    <h1 class="title">{t.title}</h1>
    <p class="muted">{t.intro}</p>
  </header>

  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code]?.title ?? content.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        <Button onclick={onretry}>{content.retry}</Button>
      {/snippet}
    </Notice>
  {:else if shown}
    {#if !canChange}
      <Notice tone="info" title={content.staffOnly.title}>{content.staffOnly.body}</Notice>
    {/if}

    <div class="groups">
      {#each shown.groups as group (group.id)}
        <Card title={group.title} description={group.help}>
          <form class="group" onsubmit={(event) => submit(event, group)} data-group={group.id} aria-busy={saving === group.id || undefined}>
            {#if view.kind === "shown" && view.error?.group === group.id}
              <Notice tone="danger" title={t.refusals[view.error.error.code]?.title ?? content.changeRefused} live>{view.error.error.message}</Notice>
            {:else if view.kind === "shown" && view.saved?.group === group.id}
              <Notice tone="success" title={view.saved.changed.length > 0 ? t.saved(group.title) : t.unchanged(group.title)} live>
                {view.saved.changed.length > 0 ? t.changedKeys(view.saved.changed) : ""}
              </Notice>
            {/if}
            {#each group.settings as setting (setting.key)}
              {@const locked = !canChange || setting.pinned !== null || saving !== undefined}
              {#if setting.kind.kind === "switch"}
                <div class="switch">
                  <label class="choice">
                    <input
                      type="checkbox"
                      class="box"
                      name={setting.key}
                      checked={(edits[group.id]?.[setting.key] ?? setting.value) === "on"}
                      disabled={locked}
                      onchange={(event) => setSwitch(group.id, setting.key, event.currentTarget.checked)}
                    />
                    <span>{setting.label}</span>
                  </label>
                  <p class="small muted">{hint(setting)}</p>
                </div>
              {:else if edits[group.id]}
                <Field
                  label={setting.label}
                  name={setting.key}
                  type={setting.kind.kind === "number" ? "number" : "text"}
                  width={setting.kind.kind === "number" ? "fit" : "fill"}
                  min={setting.kind.kind === "number" ? setting.kind.min : undefined}
                  max={setting.kind.kind === "number" ? setting.kind.max : undefined}
                  maxlength={setting.kind.kind === "text" ? setting.kind.max : undefined}
                  placeholder={setting.kind.kind === "text" ? setting.kind.placeholder : undefined}
                  autocomplete="off"
                  spellcheck={false}
                  hint={hint(setting)}
                  disabled={locked}
                  bind:value={edits[group.id]![setting.key]}
                />
              {/if}
            {/each}
            {#if editable(group)}
              <div class="actions">
                <Button type="submit" tone="accent" emphasis="solid" busy={saving === group.id} disabled={saving !== undefined}>
                  {saving === group.id ? t.saving : t.save}
                </Button>
              </div>
            {/if}
          </form>
        </Card>
      {/each}
    </div>

    <Card title={t.deployTime} description={t.deployTimeIntro}>
      <dl class="facts">
        {#each shown.deploy_time as key (key.key)}
          <dt><code>{key.key}</code></dt>
          <dd>{key.why}</dd>
        {/each}
      </dl>
    </Card>
  {/if}
</div>

<style>
  .service {
    display: grid;
    gap: var(--cl-space-m);
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .title {
    margin: 0;
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    margin: 0;
    font: var(--cl-type-small);
  }

  .groups {
    display: grid;
    gap: var(--cl-space-m);
  }

  .group {
    display: grid;
    gap: var(--cl-space-s);
  }

  .switch {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .choice {
    display: inline-flex;
    gap: var(--cl-space-xs);
    align-items: center;
  }

  .box {
    inline-size: var(--cl-space-m);
    block-size: var(--cl-space-m);
    margin: 0;
    accent-color: var(--cl-color-accent-fill);
  }

  .actions {
    display: flex;
    gap: var(--cl-space-xs);
  }

  .facts {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--cl-space-2xs) var(--cl-space-s);
    margin: 0;
  }

  .facts dd {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }
</style>
