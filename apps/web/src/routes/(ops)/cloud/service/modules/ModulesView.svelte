<!-- ModulesView: Cloud Admin's Service › Modules (modules_list): each part of the service, what it does, whether it is on and how it is, where it is set up and used, and what is in it; turning one off asks first, and only where the engine's answer says this person may. -->
<script lang="ts">
  import type { ModuleView } from "../../../../../api/generated/modules.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Switch from "#coldlight/primitives/Switch/Switch.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import type { ModulesState } from "./state.ts";

  interface Props {
    view: ModulesState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Turns `module` on or off for everyone. */
    onturn?: (module: ModuleView, on: boolean) => void;
    /** Reads the modules again. */
    onretry?: () => void;
  }

  let { view, nav, onturn, onretry }: Props = $props();

  let asking = $state(false);
  let leaving = $state<ModuleView | undefined>(undefined);

  const tones: Record<string, "success" | "danger" | "warning" | "neutral"> = { working: "success", failing: "danger", not_set_up: "warning", not_checked: "neutral" };

  function turn(module: ModuleView, on: boolean) {
    if (on) {
      onturn?.(module, true);
      return;
    }
    leaving = module;
    asking = true;
  }

  function confirm() {
    asking = false;
    if (leaving) onturn?.(leaving, false);
  }
</script>

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

{#snippet names(label: string, list: string[])}
  <div class="fact">
    <dt>{label}</dt>
    <dd>
      {#if list.length === 0}{t.technical.none}{:else}{#each list as name (name)}<code class="name">{name}</code>{/each}{/if}
    </dd>
  </div>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} helpLabel={t.how} {help} width="reading">
  {#if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>
      {view.error.message}
      {#snippet next()}<Button onclick={onretry}>{t.retry}</Button>{/snippet}
    </Notice>
  {:else}
    {@const answer = view.answer}
    {#if view.outcome?.kind === "done"}
      <Notice tone="success" title={t.done(view.outcome.title, view.outcome.on)} live />
    {:else if view.outcome?.kind === "refused"}
      <Notice tone="danger" title={t.refusals[view.outcome.error.code] ?? t.refusedTitle} live>{view.outcome.error.message}</Notice>
    {/if}
    {#if answer.modules.length === 0}<p class="note">{t.none}</p>{/if}
    {#each answer.modules as module (module.key)}
      <Card id={module.key} title={module.title} description={module.holds} emphasis="raised">
        <div class="stack">
          <p class="badges">
            <Badge tone={module.on ? "success" : "neutral"}>{module.on ? t.on : t.off}</Badge>
            <Badge tone={tones[module.health.condition] ?? "neutral"}>{t.health[module.health.condition] ?? module.health.condition}</Badge>
            {#if module.edition}<Badge>{t.edition}</Badge>{/if}
          </p>
          <p class="note">{module.health.note || t.healthHelp[module.health.condition]}</p>

          {#if module.switch === null}
            <p class="note">{t.always}</p>
          {:else if module.custom_rules}
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own flags page -->
            <p class="note">{t.custom} <a class="link" href={t.customPath(module.switch)}>{t.customLink}</a></p>
          {:else if answer.can_change}
            <Switch label={t.switch(module.title)} hint={t.switchHint} checked={module.on} busy={view.changing === module.key} onchange={(on) => turn(module, on)} />
          {:else}
            <p class="note">{t.noPermission}</p>
          {/if}

          {#if module.screens.length > 0}
            <dl class="facts">
              {#each module.screens as screen (screen.path)}
                <div class="fact">
                  <dt>{t.screens[screen.audience]}</dt>
                  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a page of this hub, as the module declares it -->
                  <dd><a class="link" href={screen.path}>{screen.title}</a></dd>
                </div>
              {/each}
            </dl>
          {/if}

          <Disclosure label={t.technical.label} surface="edged">
            <dl class="facts">
              {@render names(t.technical.endpoints, module.endpoints)}
              {@render names(t.technical.tools, module.tools)}
              {@render names(t.technical.tables, module.tables)}
              {@render names(t.technical.flag, module.switch === null ? [] : [module.switch])}
            </dl>
          </Disclosure>
        </div>
      </Card>
    {/each}
  {/if}
</PageShell>

<Dialog bind:open={asking} title={t.confirm.title(leaving?.title ?? "")} closeLabel={t.confirm.close}>
  <p class="help">{t.confirm.body}</p>
  {#snippet actions()}
    <Button emphasis="outline" onclick={() => (asking = false)}>{t.confirm.no}</Button>
    <Button tone="danger" onclick={confirm}>{t.confirm.yes}</Button>
  {/snippet}
</Dialog>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .stack,
  .facts {
    display: grid;
    gap: var(--cl-space-s);
  }

  .facts,
  .badges {
    margin: 0;
  }

  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  .fact {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-s);
    align-items: baseline;
  }

  .fact dt {
    flex: 0 0 22ch;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .fact dd {
    display: flex;
    flex: 1 1 22ch;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-xs);
    min-inline-size: 0;
    margin: 0;
    font: var(--cl-type-small);
  }

  .name {
    overflow-wrap: anywhere;
  }

  .link {
    color: var(--cl-color-accent-fg);
  }
</style>
