<!-- UpdatesView: Cloud Admin › Settings › Updates. At the top, the state in one line; then what runs now and the channel it follows; for an operator, the channel (a pinned version typed), holding updates, Update now, Roll back (confirmed in a dialog that names the version it returns to) and Back up now, each waiting while it is sent, saying when the updater has yet to pick it up, and showing the hub's refusal beside it; what a newer version changes; every update, rollback and failure as a timeline; the backups. Staff see all of it and change none; a hub whose updates are managed elsewhere says so and offers nothing. Draws only: the page reads and writes. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { BackupRecord, UpdateEvent, UpdatesSet } from "../../../../../api/generated/updates.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Switch from "#coldlight/primitives/Switch/Switch.svelte";
  import Timeline from "#coldlight/primitives/Timeline/Timeline.svelte";
  import type { TimelineTone } from "#coldlight/primitives/Timeline/Timeline.variants.ts";
  import { content } from "../../content.ts";
  import { isPage } from "../../state.ts";
  import { updates as t } from "./content.ts";
  import { statusOf, type UpdatesActName, type UpdatesChange, type UpdatesState } from "./state.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";

  interface Props {
    /** The section's pages, as tabs. */
    nav?: PageNav;
    view: UpdatesState;
    /** Sends the channel, its pinned version and whether updates are held, as one wish; `change`
     * names the control that sent it. */
    onset?: (wish: UpdatesSet, change: "channel" | "paused") => void;
    /** Asks the updater to do one thing once. */
    onact?: (act: UpdatesActName) => void;
    onretry?: () => void;
    /** Whether the rollback's confirmation is open. Bindable. */
    confirming?: boolean;
  }

  let { view, nav, onset, onact, onretry, confirming = $bindable(false) }: Props = $props();

  type Tone = "info" | "success" | "warning" | "danger";

  const shown = $derived(view.kind === "shown" ? view.answer : undefined);
  const busy = $derived(view.kind === "shown" ? view.busy : undefined);
  const done = $derived(view.kind === "shown" ? view.done : undefined);
  const locked = $derived(busy !== undefined);
  const status = $derived(shown ? statusOf(shown) : undefined);
  /** The version a rollback deploys, as the updater reports it; none when there is nothing to return to. */
  const previous = $derived(shown?.roll_back_to ?? undefined);

  const refusalOf = (change: UpdatesChange): ApiError | undefined =>
    view.kind === "shown" && view.error?.change === change ? view.error.error : undefined;
  const asked = (act: UpdatesActName) => shown?.pending.includes(act) ?? false;
  const channelName = (channel: string) => t.channels[channel]?.label ?? channel;
  const iso = (at: number) => new Date(at * 1000).toISOString();

  const runningName = $derived(t.version(shown?.running?.revision, shown?.running?.digest));
  const newestName = $derived(t.version(shown?.newest?.revision, shown?.newest?.digest));
  const previousName = $derived(previous ? t.version(previous.revision, previous.digest) : undefined);

  /** The one line at the top: what the answer says, most pressing first. */
  const line = $derived.by((): { tone: Tone; title: string; body: string } | undefined => {
    if (!status || !shown) return undefined;
    switch (status.kind) {
      case "elsewhere":
        return { tone: "info", ...t.elsewhere };
      case "never":
        return { tone: "info", ...t.status.never };
      case "stale":
        return { tone: "warning", ...t.status.stale(content.time(status.since)) };
      case "rolled_back":
        return { tone: "warning", title: t.status.rolledBack.title, body: `${status.event.reason ?? t.status.rolledBack.body} ${t.status.at(content.time(status.event.at))}` };
      case "failed":
        return { tone: "danger", title: t.status.failed.title, body: `${status.event.reason ?? t.status.failed.body} ${t.status.at(content.time(status.event.at))}` };
      case "held":
        return { tone: "info", title: t.status.held.title, body: shown.newest ? `${t.status.held.body} ${t.status.heldNewer(newestName)}` : t.status.held.body };
      case "newer":
        return { tone: "info", ...t.status.newer(newestName) };
      case "current":
        return { tone: "success", ...t.status.current };
    }
    return undefined;
  });

  /** How each event in the history went: failures and rollbacks stand out. */
  const outcomeTones: Record<string, TimelineTone> = { deployed: "success", rolled_back: "warning", failed: "danger", paused: "pending" };
  const toneOf = (event: UpdateEvent): TimelineTone => outcomeTones[event.outcome] ?? "neutral";

  // The channel form: what is chosen and typed. It follows the channel and version in force only
  // when those change, so reading again every few seconds keeps what is being typed.
  const channelInForce = $derived(shown?.channel);
  const tagInForce = $derived(shown?.tag ?? null);
  let chosen = $state("");
  let pin = $state("");
  $effect(() => {
    chosen = channelInForce ?? "";
    pin = tagInForce ?? "";
  });

  const options = $derived([
    ...Object.entries(t.channels).map(([value, each]) => ({ value, label: each.label })),
    ...(channelInForce !== undefined && !(channelInForce in t.channels) ? [{ value: channelInForce, label: channelInForce }] : []),
  ]);

  const channelError = $derived(refusalOf("channel"));
  const pausedError = $derived(refusalOf("paused"));
  /** A refusal the field itself shows (Q7), not a notice beside the form. */
  const atField = (error: ApiError) => error.code === "invalid_tag" || error.code === "invalid_channel";

  function saveChannel(event: SubmitEvent) {
    event.preventDefault();
    if (!shown || locked) return;
    const tag = chosen === "tag" ? pin.trim() || null : null;
    onset?.({ channel: chosen, tag, paused: shown.paused }, "channel");
  }

  // Holding updates: the switch moves at once and goes back to what the hub answers if it refuses.
  let held = $state(false);
  $effect(() => {
    if (shown && busy !== "paused") held = shown.paused;
  });

  function hold(on: boolean) {
    if (!shown) return;
    onset?.({ channel: shown.channel, tag: shown.tag, paused: on }, "paused");
  }

  function rollBack() {
    confirming = false;
    onact?.("roll_back");
  }

  const nowActs: UpdatesActName[] = ["update_now", "roll_back"];
</script>

{#snippet refusal(error: ApiError)}
  <Notice tone="danger" title={t.refusals[error.code]?.title ?? content.changeRefused} live>
    {error.message}{#if error.next && !isPage(error.next)}&nbsp;{error.next}{/if}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== t.paths.here}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a page the hub names in its refusal (its sign-in, one of its own), loaded in full -->
        <a class="next" href={error.next} data-sveltekit-reload>{content.goNext}</a>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet when(at: number)}
  <time datetime={iso(at)} title={content.time(at)}>{t.ago(at, shown?.server_now ?? at)}</time>
{/snippet}

{#snippet actFeedback(act: UpdatesActName)}
  {@const error = refusalOf(act)}
  {#if error}
    {@render refusal(error)}
  {:else if asked(act)}
    <p class="asked" role="status" data-asked={act}>{t.acts[act].asked}</p>
  {/if}
{/snippet}

{#snippet nowActions()}
  <Button
    tone="accent"
    emphasis={shown?.newest ? "solid" : "outline"}
    busy={busy === "update_now"}
    disabled={locked || asked("update_now")}
    onclick={() => onact?.("update_now")}
  >
    {busy === "update_now" ? t.acts.update_now.busy : t.acts.update_now.label}
  </Button>
  <Button tone="danger" busy={busy === "roll_back"} disabled={locked || asked("roll_back") || !previous} onclick={() => (confirming = true)}>
    {busy === "roll_back" ? t.acts.roll_back.busy : t.acts.roll_back.label}
  </Button>
{/snippet}

{#snippet backupActions()}
  <Button busy={busy === "backup_now"} disabled={locked || asked("backup_now")} onclick={() => onact?.("backup_now")}>
    {busy === "backup_now" ? t.acts.backup_now.busy : t.acts.backup_now.label}
  </Button>
{/snippet}

{#snippet help()}
  <p class="help">{t.help}</p>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} helpLabel={content.how} {help}>

  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code]?.title ?? content.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        <Button onclick={onretry}>{content.retry}</Button>
      {/snippet}
    </Notice>
  {:else if shown && line}
    {#if view.kind === "shown" && view.stale}
      <Notice tone="warning" title={t.stale.title} live>
        {view.stale.message}
        {t.stale.body(content.time(shown.server_now))}
        {#snippet next()}
          <Button onclick={onretry}>{content.retry}</Button>
        {/snippet}
      </Notice>
    {/if}

    <div class="status" data-status={status?.kind}>
      <Notice tone={line.tone} title={line.title}>{line.body}</Notice>
    </div>

    {#if shown.available}
      <Card title={t.now.title} emphasis="raised" actions={shown.can_change ? nowActions : undefined}>
        <div class="stack">
          <dl class="facts">
            <dt>{t.now.version}</dt>
            <dd>
              {#if shown.running}<Code code={runningName} display="inline" />{:else}{t.now.unknown}{/if}
            </dd>
            {#if shown.running && shown.running.since !== null}
              <dt>{t.now.since}</dt>
              <dd>{@render when(shown.running.since)}</dd>
            {/if}
            <dt>{t.now.channel}</dt>
            <dd>
              <span data-channel={shown.channel}>
                {shown.channel === "tag" && shown.tag ? t.pinnedTo(shown.tag) : channelName(shown.channel)}
              </span>
              {#if t.channels[shown.channel]}<span class="muted">{t.channels[shown.channel]?.help}</span>{/if}
            </dd>
            <dt>{t.now.checked}</dt>
            <dd>
              {#if shown.checked_at === null}{t.now.unknown}{:else}{@render when(shown.checked_at)}{/if}
            </dd>
          </dl>

          {#if shown.running || shown.track}
            <Disclosure label={t.now.detail}>
              <dl class="facts">
                {#if shown.running}
                  <dt>{t.now.image}</dt>
                  <dd><Code code={shown.running.digest} display="inline" /></dd>
                {/if}
                {#if shown.track}
                  <dt>{t.now.follows}</dt>
                  <dd><Code code={shown.track} display="inline" /></dd>
                {/if}
                {#if shown.newest}
                  <dt>{t.now.newest}</dt>
                  <dd><Code code={shown.newest.digest} display="inline" /></dd>
                {/if}
              </dl>
            </Disclosure>
          {/if}

          {#if shown.can_change}
            {#each nowActs as act (act)}
              {@render actFeedback(act)}
            {/each}
          {/if}
        </div>
      </Card>

      {#if shown.can_change}
        <Card title={t.controls.title} description={t.controls.description}>
          <div class="stack">
            <form class="stack" onsubmit={saveChannel} data-change="channel" aria-busy={busy === "channel" || undefined}>
              <Select
                label={t.controls.channel}
                {options}
                bind:value={chosen}
                name="channel"
                width="fit"
                hint={t.channels[chosen]?.help}
                error={channelError?.code === "invalid_channel" ? channelError.message : undefined}
                disabled={locked}
              />
              {#if chosen === "tag"}
                <Field
                  label={t.controls.version}
                  bind:value={pin}
                  name="tag"
                  width="fit"
                  hint={t.controls.versionHint}
                  error={channelError?.code === "invalid_tag" ? channelError.message : undefined}
                  required
                  autocomplete="off"
                  spellcheck={false}
                  disabled={locked}
                />
              {/if}
              {#if channelError && !atField(channelError)}
                {@render refusal(channelError)}
              {:else if done === "channel"}
                <Notice tone="success" title={t.controls.saved(shown.channel === "tag" && shown.tag ? t.pinnedTo(shown.tag) : channelName(shown.channel))} live>
                  {t.controls.pickedUp}
                </Notice>
              {/if}
              <div class="actions">
                <Button type="submit" tone="accent" busy={busy === "channel"} disabled={locked}>
                  {busy === "channel" ? t.controls.saving : t.controls.save}
                </Button>
              </div>
            </form>

            <div class="stack" data-change="paused">
              <Switch
                label={t.controls.hold}
                bind:checked={held}
                name="paused"
                hint={t.controls.holdHint}
                busy={busy === "paused"}
                disabled={locked && busy !== "paused"}
                onchange={hold}
              />
              {#if pausedError}
                {@render refusal(pausedError)}
              {:else if done === "paused"}
                <Notice tone="success" title={shown.paused ? t.controls.held : t.controls.released} live>{t.controls.pickedUp}</Notice>
              {/if}
            </div>
          </div>
        </Card>
      {:else}
        <Notice tone="info" title={content.staffOnly.title}>{content.staffOnly.needs("service:manage")}</Notice>
      {/if}

      {#if shown.newest}
        <Card
          title={t.notes.title}
          description={shown.notes.length > 0 ? t.notes.description(shown.notes.length, runningName, newestName) : undefined}
        >
          <List items={shown.notes} key={(note) => note.revision} label={t.notes.label} density="compact">
            {#snippet item(note)}
              <span class="note"><Code code={t.version(note.revision, null)} display="inline" /> <span>{note.title}</span></span>
            {/snippet}
            {#snippet empty()}
              <p class="muted">{t.notes.none}</p>
            {/snippet}
          </List>
        </Card>
      {/if}

      <div class="columns">
        <Card title={t.history.title} description={t.history.description}>
          <Timeline items={shown.history} key={(event) => `${event.at} ${event.outcome} ${event.digest ?? ""}`} label={t.history.label} tone={toneOf}>
            {#snippet item(event)}
              <div class="event" data-outcome={event.outcome}>
                <span class="head">
                  <Badge tone={toneOf(event)}>{t.history.outcomes[event.outcome] ?? event.outcome}</Badge>
                  {#if event.revision || event.digest}<Code code={t.version(event.revision, event.digest)} display="inline" />{/if}
                  <span class="muted">{@render when(event.at)}</span>
                </span>
                {#if event.reason}<span class="reason">{event.reason}</span>{/if}
              </div>
            {/snippet}
            {#snippet empty()}
              <p class="muted">{t.history.empty}</p>
            {/snippet}
          </Timeline>
        </Card>

        <Card title={t.backups.title} description={t.backups.description} actions={shown.can_change ? backupActions : undefined}>
          <div class="stack">
            {#if shown.can_change}{@render actFeedback("backup_now")}{/if}
            <List items={shown.backups} key={(backup: BackupRecord) => String(backup.at)} label={t.backups.label} density="compact">
              {#snippet item(backup)}
                <div class="event" data-ok={backup.ok}>
                  <span class="head">
                    <Badge tone={backup.ok ? "success" : "danger"}>{backup.ok ? t.backups.ok : t.backups.failed}</Badge>
                    <span class="muted">{@render when(backup.at)}</span>
                  </span>
                  {#if backup.db_bytes !== null || backup.state_bytes !== null}
                    <span>{t.backups.sizes(backup.db_bytes === null ? null : t.size(backup.db_bytes), backup.state_bytes === null ? null : t.size(backup.state_bytes))}</span>
                  {/if}
                  {#if backup.reason}<span class="reason">{backup.reason}</span>{/if}
                </div>
              {/snippet}
              {#snippet empty()}
                <p class="muted">{t.backups.empty}</p>
              {/snippet}
            </List>
          </div>
        </Card>
      </div>
    {/if}
  {/if}
</PageShell>

{#if shown?.can_change && shown.available}
  <Dialog
    bind:open={confirming}
    tone="danger"
    title={previousName ? t.rollBack.title(previousName) : t.rollBack.titleUnknown}
    description={t.rollBack.description}
    closeLabel={t.rollBack.close}
  >
    <p class="confirm">
      {previousName ? t.rollBack.body(runningName, previousName) : t.rollBack.bodyUnknown(runningName)}
    </p>
    {#snippet actions()}
      <Button onclick={() => (confirming = false)}>{t.rollBack.cancel}</Button>
      <Button tone="danger" emphasis="solid" onclick={rollBack}>{t.rollBack.confirm}</Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .help {
    margin: 0;
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .stack {
    display: grid;
    gap: var(--cl-space-s);
  }

  .facts {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--cl-space-2xs) var(--cl-space-s);
    margin: 0;
  }

  .facts dt {
    color: var(--cl-color-fg-muted);
  }

  .facts dd {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    margin: 0;
    min-inline-size: 0;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }

  .asked {
    margin: 0;
    color: var(--cl-color-pending-fg);
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 44ch), 1fr));
    gap: var(--cl-space-m);
    align-items: start;
  }

  .event {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
  }

  .reason {
    overflow-wrap: anywhere;
  }

  .note {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--cl-space-2xs);
  }

  .next {
    color: var(--cl-color-accent-fg);
  }

  .confirm {
    margin: 0;
  }
</style>
