<!-- ServiceView: Settings' Service, the settings the service reads while it runs, a card per group (new accounts and their limits, passwords, machine updates, workflow links, visits, feedback), each saved on its own, all of it or nothing, and in force at once. Each control shows its name and range; what each setting does, and where a pinned one is changed, is folded under its card. A setting the hub's configuration pins is marked and not offered. Then, folded away, what is set when the service is deployed, and why. Staff see it without changing it. -->
<script lang="ts">
  import type { SettingsGroup, SettingView } from "../../../../../api/generated/settings.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Switch from "#coldlight/primitives/Switch/Switch.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content } from "../../content.ts";
  import type { ServiceSettingsState } from "../../state.ts";
  import { service as t } from "./content.ts";

  interface Props {
    /** The section's pages, as tabs. */
    nav?: PageNav;
    view: ServiceSettingsState;
    onsave?: (group: string, values: Record<string, string>) => void;
    onretry?: () => void;
  }

  let { view, nav, onsave, onretry }: Props = $props();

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

  /** Under a control: its range, and whether the configuration pins it; what it does is under the card. */
  function hint(setting: SettingView): string | undefined {
    const parts: string[] = [];
    if (setting.kind.kind === "number") parts.push(t.range(setting.kind.unit, setting.kind.min, setting.kind.max));
    if (setting.pinned) parts.push(t.pinned);
    return parts.length > 0 ? parts.join(" ") : undefined;
  }

  /** What a setting does, in the hub's words, with where a pinned one is changed. */
  const about = (setting: SettingView) =>
    [setting.help, setting.kind.kind === "text" ? setting.kind.empty : null, setting.pinned].filter(Boolean).join(" ");

  function setSwitch(group: string, key: string, on: boolean) {
    const values = edits[group];
    if (values) values[key] = on ? "on" : "off";
  }
</script>

{#snippet help()}
  <p class="help">{t.help}</p>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} helpLabel={content.how} {help} width="reading">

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
      <Notice tone="info" title={content.staffOnly.title}>{content.staffOnly.needs("settings:manage")}</Notice>
    {/if}

    <div class="groups">
      {#each shown.groups as group (group.id)}
        <Card title={group.title}>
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
                <Switch
                  label={setting.label}
                  name={setting.key}
                  checked={(edits[group.id]?.[setting.key] ?? setting.value) === "on"}
                  disabled={locked}
                  hint={hint(setting)}
                  onchange={(on) => setSwitch(group.id, setting.key, on)}
                />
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
            <Disclosure label={t.about}>
              <p class="help">{group.help}</p>
              <dl class="facts">
                {#each group.settings as setting (setting.key)}
                  <dt>{setting.label}</dt>
                  <dd>{about(setting)}</dd>
                {/each}
              </dl>
            </Disclosure>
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

    <Disclosure label={t.deployTime} detail={t.deployCount(shown.deploy_time.length)} surface="edged">
      <p class="help">{t.deployTimeIntro}</p>
      <dl class="facts">
        {#each shown.deploy_time as key (key.key)}
          <dt><code>{key.key}</code></dt>
          <dd>{key.why}</dd>
        {/each}
      </dl>
    </Disclosure>
  {/if}
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
    color: var(--cl-color-fg-muted);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .groups {
    display: grid;
    gap: var(--cl-space-m);
  }

  .group {
    display: grid;
    gap: var(--cl-space-s);
  }

  .actions {
    display: flex;
    gap: var(--cl-space-xs);
  }

  /* Each name beside what it says; a long name takes at most two fifths of the line and breaks
     there, so on a phone neither reaches past the screen (ui.md Q16). */
  .facts {
    display: grid;
    grid-template-columns: fit-content(40%) minmax(0, 1fr);
    gap: var(--cl-space-2xs) var(--cl-space-s);
    margin: 0;
  }

  .facts :is(dt, dd) {
    overflow-wrap: anywhere;
  }

  .facts dd {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }
</style>
