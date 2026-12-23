<!-- DiagnosticsView: Cloud Admin's Service › Diagnostics (observe_levels_get): level 1 (sending to the telemetry provider: on or paused, where, who changed it), level 2 (each account recorded in full, who turned it on and when it ends, and turning it on for a customer), level 3 (the whole hub at debug, for at most an hour) and what was turned on lately; each control only where the engine's answer says this person may. -->
<script lang="ts">
  import type { Window } from "../../../../../api/generated/observe.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Switch from "#coldlight/primitives/Switch/Switch.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import type { DiagnosticsState } from "./state.ts";

  interface Props {
    view: DiagnosticsState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Level 1 on or paused. */
    onservice?: (on: boolean) => void;
    /** Level 2 for `account` for `hours`, or off. */
    onadvance?: (account: string, on: boolean, hours?: number) => void;
    /** Level 3 for `minutes`, or off. */
    ondebug?: (on: boolean, minutes?: number) => void;
  }

  let { view, nav, onservice, onadvance, ondebug }: Props = $props();

  let account = $state("");
  let hours = $state("24");
  let minutes = $state("30");

  const who = (window: Window) => window.by_name ?? window.by;
  const whom = (window: Window) => (window.account ? (window.account_name ? `${window.account_name} (${window.account})` : window.account) : t.ended.hub);

  function advance(event: SubmitEvent) {
    event.preventDefault();
    const id = account.trim();
    if (id !== "") onadvance?.(id, true, Number(hours));
  }
</script>

{#snippet help()}
  <p class="help">{t.help}</p>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} helpLabel={t.how} {help} width="reading">
  {#if view.kind === "loading"}
    <p class="intro" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone={view.error.code === "not_available" ? "info" : "danger"} title={t.refusals[view.error.code] ?? t.refusedTitle} live>{view.error.message}</Notice>
  {:else}
    {@const levels = view.levels}
    {@const service = levels.service}
    {#if view.outcome?.kind === "done"}
      <Notice tone="success" title={t.recorded(view.outcome.recorded)} live />
    {:else if view.outcome?.kind === "refused"}
      <Notice tone="danger" title={t.refusals[view.outcome.error.code] ?? t.refusedTitle} live>{view.outcome.error.message}</Notice>
    {/if}

    <Card title={t.service.title} emphasis="raised">
      <div class="stack">
        <p class="body">
          {#if service.on && service.sending && service.target}
            {t.service.sending(service.target, service.from ?? "")}
          {:else if service.on}
            {t.service.noTarget}
          {:else if service.target}
            {t.service.paused}
          {:else}
            {t.service.noTargetOff}
          {/if}
        </p>
        {#if service.can_change}
          <Switch label={t.service.switch} hint={t.service.hint} checked={service.on} busy={view.changing} onchange={(on) => onservice?.(on)} />
        {/if}
        <p class="note">
          {service.changed_by && service.changed_at ? t.service.changed(service.changed_by, t.time(service.changed_at)) : t.service.asShipped}
          {t.service.sample(levels.sample ?? 0)}
        </p>
        {#if !service.target}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own providers page -->
          <p class="note"><a class="link" href={t.service.settingsPath}>{t.service.settings}</a></p>
        {/if}
      </div>
    </Card>

    <Card title={t.advanced.title} emphasis="raised">
      <div class="stack">
        <p class="body">{t.advanced.intro(levels.advanced_most_hours)}</p>
        {#if levels.advanced.length === 0}
          <p class="note">{t.advanced.none}</p>
        {:else}
          <ul class="windows">
            {#each levels.advanced as window (window.id)}
              <li class="window">
                <span>{t.advanced.who(whom(window), who(window), t.time(window.ends_at))}</span>
                {#if levels.can_advance || window.yours}
                  <Button emphasis="outline" busy={view.changing} onclick={() => onadvance?.(window.account ?? "", false)}>{t.advanced.turnOff}</Button>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}
        {#if levels.can_advance}
          <form class="form" onsubmit={advance}>
            <div class="grow"><Field label={t.advanced.account} hint={t.advanced.accountHint} bind:value={account} width="fill" /></div>
            <Select label={t.advanced.hours} bind:value={hours} options={t.hoursChoices.filter((each) => each <= levels.advanced_most_hours).map((each) => ({ value: String(each), label: t.advanced.hoursOption(each) }))} width="fit" />
            <Button type="submit" tone="accent" busy={view.changing}>{t.advanced.turnOn}</Button>
          </form>
        {:else}
          <p class="note">{t.advanced.noPermission}</p>
        {/if}
      </div>
    </Card>

    <Card title={t.debug.title} emphasis="raised">
      <div class="stack">
        <p class="body">{t.debug.intro(levels.debug_most_minutes)}</p>
        <p class="state" role="status">{levels.debug ? t.debug.on(who(levels.debug), t.time(levels.debug.ends_at)) : t.debug.off}</p>
        {#if levels.can_debug}
          {#if levels.debug}
            <div class="form">
              <Button tone="danger" busy={view.changing} onclick={() => ondebug?.(false)}>{t.debug.turnOff}</Button>
            </div>
          {:else}
            <div class="form">
              <Select label={t.debug.minutes} bind:value={minutes} options={t.minutesChoices.filter((each) => each <= levels.debug_most_minutes).map((each) => ({ value: String(each), label: t.debug.minutesOption(each) }))} width="fit" />
              <Button tone="accent" busy={view.changing} onclick={() => ondebug?.(true, Number(minutes))}>{t.debug.turnOn}</Button>
            </div>
          {/if}
        {:else}
          <p class="note">{t.debug.noPermission}</p>
        {/if}
      </div>
    </Card>

    <section class="part" aria-labelledby="ended">
      <h2 class="subtitle" id="ended">{t.ended.title}</h2>
      {#if levels.ended.length === 0}
        <p class="note">{t.ended.none}</p>
      {:else}
        <ul class="history">
          {#each levels.ended as window (window.id)}
            <li class="note">{t.ended.line(window.level, whom(window), who(window), t.time(window.started_at), t.time(window.ended_at ?? window.ends_at), window.ended_by)}</li>
          {/each}
        </ul>
      {/if}
      <p class="note">{t.traces(levels.traces_kept_hours)}</p>
    </section>

    <Disclosure label={t.technical.label} surface="edged">
      <p class="note">{t.technical.body}</p>
    </Disclosure>
  {/if}
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .intro {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .body,
  .state {
    margin: 0;
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .subtitle {
    margin: 0;
    font: var(--cl-type-title);
  }

  .part {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .link {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-small);
  }

  .stack {
    display: grid;
    gap: var(--cl-space-s);
  }

  .windows,
  .history {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .window {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
    justify-content: space-between;
    padding: var(--cl-space-xs);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-soft);
    overflow-wrap: anywhere;
  }

  .form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: end;
  }

  .grow {
    flex: 1 1 28ch;
  }
</style>
