<!-- FlagsView: Settings › Flags (flags_list): every flag the hub declares, by kind (unfinished work behind a release flag with its last day, and the switches the service keeps), with what it ships with on each edition, the rules staff set and the ones it ships with, what it is now for the person reading and for someone signed out, and who changed it last; for someone with settings:manage, a rule added, changed, moved or removed through the app's own confirm step, then in force at once and on the audit chain. A flag changed on a page of its own (the sign-up rule) says so and leads there. The latest changes, with who and when, under them. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { FlagChange, FlagView, Rule } from "../../../../../api/generated/flags.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Diff from "#coldlight/primitives/Diff/Diff.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Timeline from "#coldlight/primitives/Timeline/Timeline.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import {
    CONDITION_KINDS,
    conditionOf,
    due,
    partsOf,
    ruleText,
    rulesText,
    valueOf,
    valuesOf,
    valueText,
    whoText,
    type ConditionDraft,
    type ConditionKind,
    type FlagsState,
  } from "./state.ts";

  interface Props {
    view: FlagsState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Keeps `rules` as the flag `key`'s rules, all of them, in order. */
    onset?: (key: string, rules: Rule[]) => void;
    /** Reads the flags again. */
    onretry?: () => void;
  }

  let { view, nav, onset, onretry }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view : undefined);
  const canChange = $derived(shown?.answer.can_change ?? false);
  const groups = $derived(
    (["release", "ops"] as const).map((kind) => ({ kind, flags: (shown?.answer.flags ?? []).filter((flag) => flag.kind === kind) })).filter((group) => group.flags.length > 0),
  );
  const dueNow = $derived(shown ? due(shown.answer) : { soon: 0, past: 0 });

  /** The editor: a new rule for `flag` (`at` undefined), or its rule `at` to change. */
  let editorOpen = $state(false);
  let editing = $state<{ flag: FlagView; at?: number } | undefined>(undefined);
  let conditions = $state<ConditionDraft[]>([]);
  let choice = $state("");
  let missing = $state(false);

  /** The confirm step: the flag's rules now and as the change would leave them. */
  let confirmOpen = $state(false);
  let pending = $state<{ key: string; title: string; before: Rule[]; after: Rule[]; danger: boolean } | undefined>(undefined);

  const conditionChoices = CONDITION_KINDS.map((kind) => ({ value: kind, label: t.conditions[kind] ?? kind }));
  const wordChoices: Partial<Record<ConditionKind, Array<{ value: string; label: string }>>> = {
    edition: Object.entries(t.editions).map(([value, label]) => ({ value, label })),
    host: Object.entries(t.hosts).map(([value, label]) => ({ value, label })),
    channel: Object.entries(t.channels).map(([value, label]) => ({ value, label })),
  };

  function open(flag: FlagView, at?: number) {
    const rule = at === undefined ? undefined : flag.rules[at];
    editing = { flag, at };
    conditions = rule ? rule.when.map(partsOf) : [];
    choice = rule ? String(rule.value) : (valuesOf(flag)[0]?.value ?? "");
    missing = false;
    editorOpen = true;
  }

  function addCondition() {
    conditions = [...conditions, { kind: "role", word: "" }];
  }

  function kindChanged(at: number, kind: string) {
    const first = wordChoices[kind as ConditionKind]?.[0]?.value ?? "";
    conditions = conditions.map((each, n) => (n === at ? { kind: kind as ConditionKind, word: first } : each));
  }

  function ask(flag: FlagView, after: Rule[], title: string, danger = false) {
    pending = { key: flag.key, title, before: flag.rules, after, danger };
    confirmOpen = true;
  }

  function review(event: SubmitEvent) {
    event.preventDefault();
    if (!editing) return;
    if (conditions.some((each) => each.word.trim() === "")) {
      missing = true;
      return;
    }
    const { flag, at } = editing;
    const rule: Rule = { when: conditions.map(conditionOf), value: valueOf(flag, choice) };
    const after = at === undefined ? [...flag.rules, rule] : flag.rules.map((each, n) => (n === at ? rule : each));
    editorOpen = false;
    ask(flag, after, t.confirm.title(flag.key));
  }

  function move(flag: FlagView, at: number, by: -1 | 1) {
    const after = [...flag.rules];
    const [rule] = after.splice(at, 1);
    if (rule) after.splice(at + by, 0, rule);
    ask(flag, after, t.confirm.title(flag.key));
  }

  function confirm() {
    if (pending) onset?.(pending.key, pending.after);
    confirmOpen = false;
  }

  function lastDayText(flag: FlagView) {
    const day = flag.last_day;
    if (!day) return "";
    return t.lastDay[day.due](day.date, day.days_left);
  }

  const lastDayTone = (flag: FlagView) => (flag.last_day?.due === "past" ? "danger" : flag.last_day?.due === "soon" ? "warning" : "neutral");

  function changeText(change: FlagChange) {
    return change.rules === null ? t.history.reset(change.key) : t.history.set(change.key, change.rules.length);
  }
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={t.refusals[error.code]?.title ?? title} live>
    {error.message}
    {#snippet next()}
      {#if error.next?.startsWith("/") && error.code === "changed_elsewhere"}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the page the engine names as this flag's own -->
        <a class="way" href={error.next}>{t.rules.homeLink}</a>
      {:else if onretry}
        <Button onclick={onretry}>{t.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet status()}
  {#if shown}
    <div class="status">
      <Badge>{t.count(shown.answer.flags.length)}</Badge>
      {#if dueNow.past > 0}<Badge tone="danger">{t.pastCount(dueNow.past)}</Badge>{/if}
      {#if dueNow.soon > 0}<Badge tone="warning">{t.dueCount(dueNow.soon)}</Badge>{/if}
    </div>
  {/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

{#snippet value(evaluation: FlagView["evaluation"])}
  <span class="value"><Badge tone={evaluation.value === true ? "success" : "neutral"}>{valueText(evaluation.value)}</Badge><span class="why">{t.reasons[evaluation.reason] ?? evaluation.reason}</span></span>
{/snippet}

{#snippet flagCard(flag: FlagView)}
  {@const changeable = canChange && flag.home === null}
  <Card id={flag.key} title={flag.key} description={flag.label} headingLevel={3}>
    {#snippet actions()}
      {#if changeable}
        <Button emphasis="quiet" busy={shown?.busy === flag.key} onclick={() => open(flag)}>{t.rules.add}</Button>
      {/if}
    {/snippet}
    <p class="badges">
      <Badge tone={flag.kind === "release" ? "pending" : "accent"}>{t.kind[flag.kind]}</Badge>
      {#if flag.last_day}<Badge tone={lastDayTone(flag)}>{lastDayText(flag)}</Badge>{/if}
      <Badge>{t.facts.owner(flag.owner)}</Badge>
    </p>
    <dl class="facts">
      <div><dt>{t.facts.you}</dt><dd>{@render value(flag.evaluation)}</dd></div>
      <div><dt>{t.facts.signedOut}</dt><dd>{@render value(flag.signed_out)}</dd></div>
      <div class="wide">
        <dt>{t.facts.shipped(t.channelWords[shown?.answer.channel ?? ""] ?? shown?.answer.channel ?? "")}</dt>
        <dd class="shipped">
          {#each flag.shipped as each (each.edition)}<span class="edition">{t.editions[each.edition] ?? each.edition} <Badge tone={each.value === true ? "success" : "neutral"}>{valueText(each.value)}</Badge></span>{/each}
        </dd>
      </div>
    </dl>

    {#if flag.home}
      <Notice tone="info" title={t.rules.home}>
        {t.rules.homeBody}
        {#snippet next()}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the page the engine names as this flag's own -->
          <a class="way" href={flag.home}>{t.rules.homeLink}</a>
        {/snippet}
      </Notice>
    {/if}

    <section class="rules" aria-label={t.rules.list(flag.key)}>
      <h4 class="rules-title">{t.rules.title} <span class="hint">{t.rules.hint}</span></h4>
      {#if flag.rules.length === 0}
        <p class="note">{t.rules.none}</p>
      {:else}
        <ol class="rule-list">
          {#each flag.rules as rule, at (at)}
            <li class="rule">
              <span class="who">{whoText(rule)}</span>
              <span class="then" aria-hidden="true">{t.rules.then}</span>
              <Badge tone={rule.value === true ? "success" : "neutral"}>{valueText(rule.value)}</Badge>
              {#if changeable}
                <span class="rule-actions">
                  <Button emphasis="quiet" aria-label={t.rules.upLabel(at + 1)} disabled={at === 0} onclick={() => move(flag, at, -1)}>{t.rules.up}</Button>
                  <Button emphasis="quiet" aria-label={t.rules.downLabel(at + 1)} disabled={at === flag.rules.length - 1} onclick={() => move(flag, at, 1)}>{t.rules.down}</Button>
                  <Button emphasis="quiet" aria-label={t.rules.editLabel(at + 1)} onclick={() => open(flag, at)}>{t.rules.edit}</Button>
                  <Button
                    tone="danger"
                    emphasis="quiet"
                    aria-label={t.rules.removeLabel(at + 1)}
                    onclick={() =>
                      ask(
                        flag,
                        flag.rules.filter((_, n) => n !== at),
                        t.confirm.removeTitle(at + 1, flag.key),
                        true,
                      )}>{t.rules.remove}</Button
                  >
                </span>
              {/if}
            </li>
          {/each}
        </ol>
        {#if changeable}
          <p class="reset"><Button tone="danger" emphasis="outline" onclick={() => ask(flag, [], t.confirm.resetTitle(flag.key), true)}>{t.rules.reset}</Button></p>
        {/if}
      {/if}
      {#if flag.changed_by && flag.changed_at}
        <p class="note">{t.rules.changed(flag.changed_by, t.time(flag.changed_at))}</p>
      {/if}
    </section>

    <Disclosure label={t.rules.declared} detail={String(flag.declared.length)}>
      {#if flag.declared.length === 0}
        <p class="note">{t.rules.declaredNone}</p>
      {:else}
        <ol class="declared">
          {#each flag.declared as rule, at (at)}<li>{ruleText(rule)}</li>{/each}
          <li class="note">{t.rules.everyone} {t.rules.then} {valueText(flag.default)}</li>
        </ol>
      {/if}
    </Disclosure>
  </Card>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status} helpLabel={t.how} {help}>
  {#if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, t.refusedTitle)}
  {:else}
    {#if view.error}
      {@render refusal(view.error.error, t.changeRefused)}
    {:else if view.saved}
      <Notice tone="success" title={t.saved(view.saved)} live />
    {/if}
    {#if !view.answer.can_change}
      <Notice tone="info" title={t.viewOnly.title}>{t.viewOnly.body}</Notice>
    {/if}

    {#each groups as group (group.kind)}
      <section class="group" aria-labelledby={`group-${group.kind}`}>
        <h2 class="group-title" id={`group-${group.kind}`}>{t.groups[group.kind].title}</h2>
        <p class="note">{t.groups[group.kind].about}</p>
        <ul class="flags">
          {#each group.flags as flag (flag.key)}<li>{@render flagCard(flag)}</li>{/each}
        </ul>
      </section>
    {/each}

    <Card title={t.history.title} headingLevel={2}>
      <Timeline items={view.answer.changes} key={(change) => `${change.at}-${change.key}`} label={t.history.label} tone={(change) => (change.rules === null ? "warning" : "neutral")}>
        {#snippet item(change)}
          <p class="change-what">{changeText(change)}</p>
          {#if change.rules && change.rules.length > 0}
            <p class="change-rules">{change.rules.map(ruleText).join("; ")}</p>
          {/if}
          <p class="note">{t.history.by(change.by, change.you)} · {t.time(change.at)}</p>
        {/snippet}
        {#snippet empty()}
          <p class="note">{t.history.empty}</p>
        {/snippet}
      </Timeline>
    </Card>
  {/if}
</PageShell>

<Dialog
  bind:open={editorOpen}
  title={editing ? (editing.at === undefined ? t.editor.addTitle(editing.flag.key) : t.editor.editTitle(editing.at + 1, editing.flag.key)) : ""}
  description={t.editor.description}
  closeLabel={t.editor.close}
  onclose={() => (editing = undefined)}
>
  <form class="form" id="rule-form" onsubmit={review}>
    <fieldset class="when">
      <legend>{t.editor.when}</legend>
      {#if conditions.length === 0}
        <p class="note">{t.editor.noConditions}</p>
      {/if}
      {#each conditions as condition, at (at)}
        <div class="condition">
          <Select label={t.editor.kind(at + 1)} options={conditionChoices} value={condition.kind} width="fit" onchange={(event: Event) => kindChanged(at, (event.currentTarget as HTMLSelectElement).value)} />
          {#if wordChoices[condition.kind]}
            <Select label={t.editor.value(at + 1)} options={wordChoices[condition.kind] ?? []} bind:value={condition.word} />
          {:else}
            <Field label={t.editor.value(at + 1)} hint={t.conditionHints[condition.kind]} bind:value={condition.word} maxlength={120} autocomplete="off" />
          {/if}
          <Button tone="danger" emphasis="quiet" aria-label={t.editor.removeCondition(at + 1)} onclick={() => (conditions = conditions.filter((_, n) => n !== at))}>{t.rules.remove}</Button>
        </div>
      {/each}
      {#if conditions.length < 8}
        <Button emphasis="outline" onclick={addCondition}>{t.editor.addCondition}</Button>
      {/if}
    </fieldset>
    {#if editing}
      <Select label={t.editor.then} options={valuesOf(editing.flag)} bind:value={choice} />
    {/if}
    {#if missing}
      <Notice tone="danger" title={t.editor.needsWord} live />
    {/if}
  </form>
  {#snippet actions()}
    <Button onclick={() => (editorOpen = false)}>{t.editor.cancel}</Button>
    <Button tone="accent" emphasis="solid" type="submit" form="rule-form">{t.editor.next}</Button>
  {/snippet}
</Dialog>

<Dialog bind:open={confirmOpen} title={pending?.title ?? ""} description={t.confirm.description} closeLabel={t.confirm.close} tone={pending?.danger ? "danger" : "neutral"} onclose={() => (pending = undefined)}>
  {#if pending}
    <Diff label={t.confirm.label(pending.key)} before={rulesText(pending.before)} after={rulesText(pending.after)} addedLabel={t.confirm.added} removedLabel={t.confirm.removed} wrap="wrap">
      {#snippet unchanged()}<p class="note">{t.confirm.unchanged}</p>{/snippet}
    </Diff>
  {/if}
  {#snippet actions()}
    <Button onclick={() => (confirmOpen = false)}>{t.confirm.cancel}</Button>
    <Button tone={pending?.danger ? "danger" : "accent"} emphasis="solid" onclick={confirm}>{t.confirm.confirm}</Button>
  {/snippet}
</Dialog>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  /* A way to another page, in the accent's own text colour, light and dark. */
  .way {
    color: var(--cl-color-accent-fg);
    font-weight: var(--cl-weight-medium);
  }

  .way:hover {
    color: var(--cl-color-accent-fg-lit);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .status,
  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
    margin: 0;
  }

  .group {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .group-title {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .flags {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(46ch, 100%), 1fr));
    gap: var(--cl-space-s);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--cl-space-xs) var(--cl-space-s);
    margin: var(--cl-space-xs) 0;
  }

  .facts .wide {
    grid-column: 1 / -1;
  }

  .facts div {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  dt {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  dd {
    margin: 0;
  }

  .value {
    display: inline-flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
    align-items: baseline;
  }

  .why {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .shipped {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs) var(--cl-space-m);
  }

  .edition {
    display: inline-flex;
    gap: var(--cl-space-2xs);
    align-items: baseline;
  }

  .rules {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: var(--cl-space-xs) 0;
    padding-top: var(--cl-space-xs);
    border-top: var(--cl-line-thin) solid var(--cl-color-border-default);
  }

  .rules-title {
    margin: 0;
    font: var(--cl-type-label);
  }

  .hint {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .rule-list,
  .declared {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding-inline-start: var(--cl-space-m);
  }

  .rule {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
    align-items: center;
  }

  .who {
    overflow-wrap: anywhere;
  }

  .then {
    color: var(--cl-color-fg-muted);
  }

  .rule-actions {
    display: inline-flex;
    flex-wrap: wrap;
    margin-inline-start: auto;
  }

  .reset {
    margin: 0;
  }

  .change-what,
  .change-rules {
    margin: 0;
  }

  .change-rules {
    overflow-wrap: anywhere;
    font: var(--cl-type-small);
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
  }

  .when {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
    padding: 0;
    border: 0;
  }

  .when legend {
    margin-bottom: var(--cl-space-2xs);
    font: var(--cl-type-label);
  }

  /* A condition's kind, its word and its removal on one line, wrapping on a phone. */
  .condition {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(18ch, 100%), 1fr));
    gap: var(--cl-space-xs);
    align-items: end;
  }
</style>
