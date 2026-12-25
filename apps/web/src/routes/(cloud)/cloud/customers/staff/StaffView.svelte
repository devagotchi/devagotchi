<!-- StaffView: Customers' Staff, everyone who holds a role on the hosted hub, each role with who gave it, since when and until when; for someone with staff:manage, a role given to a person on the staff for good or until a day, a role taken away, and a one-time link that brings someone new onto the staff. Only roles the person's own permissions cover are offered. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { GrantView } from "../../../../../api/generated/authz.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import { untilOf, type StaffState } from "./state.ts";

  interface Props {
    view: StaffState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Now, in Unix seconds: when an end date is checked against. */
    now?: number;
    /** Makes a one-time link that brings someone onto the staff (`staff`: Read-only, `operator`: Admin). */
    oninvite?: (role: string) => void;
    /** Gives `role` to `account`, for good or until `until` (Unix seconds). */
    ongrant?: (account: string, role: string, until?: number) => void;
    /** Takes `role` from `account`. */
    onremove?: (account: string, role: string) => void;
    /** Reads the staff again. */
    onretry?: () => void;
    /** Goes to a page a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, nav, now = Math.floor(Date.now() / 1000), oninvite, ongrant, onremove, onretry, onnext }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view : undefined);
  const canChange = $derived(shown?.staff.can_change ?? false);
  const busy = $derived(shown?.busy);
  const giveable = $derived((shown?.staff.roles ?? []).filter((role) => role.yours));
  const yours = $derived(new Set(giveable.map((role) => role.id)));

  type Row = GrantView & { account: string; name: string; you: boolean };
  const rows = $derived<Row[]>((shown?.staff.people ?? []).flatMap((person) => person.grants.map((grant) => ({ ...grant, account: person.account, name: person.name, you: person.you }))));

  const columns = [
    { key: "who", label: t.columns.who },
    { key: "role", label: t.columns.role },
    { key: "when", label: t.columns.when },
    { key: "actions", label: t.columns.actions, labelHidden: true },
  ];

  // Unset, so each list starts on its first choice.
  let person = $state<string | undefined>(undefined);
  let role = $state<string | undefined>(undefined);
  let ends = $state("");
  let endsError = $state<string | undefined>(undefined);

  function give(event: SubmitEvent) {
    event.preventDefault();
    const until = untilOf(ends, now);
    if (until === null) {
      endsError = t.give.endsInvalid;
      return;
    }
    endsError = undefined;
    if (person && role) ongrant?.(person, role, until);
  }
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={t.refusals[error.code]?.title ?? title} live>
    {error.message}
    {#snippet next()}
      {#if error.next?.startsWith("/") && error.next !== t.paths.staff}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>{t.refusals[error.code]?.action ?? t.goNext}</Button>
      {:else if onretry}
        <Button onclick={onretry}>{t.refusals[error.code]?.action ?? t.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet cell(row: Row, key: string)}
  {#if key === "who"}
    {row.name}{#if row.you}&nbsp;<Badge tone="accent">{t.you}</Badge>{/if}
  {:else if key === "role"}
    <Badge tone={row.expired ? "warning" : row.role === "admin" ? "accent" : "neutral"}>{row.role_name}</Badge>
  {:else if key === "when"}
    <span class="when">{t.given(row.granted_by === "server" ? t.server : row.granted_by, t.time(row.granted_at))}</span>
    <span class="when">
      {#if row.expires_at === null}
        {t.forGood}
      {:else if row.expired}
        {t.ranOut(t.time(row.expires_at))}
      {:else}
        {t.until(t.time(row.expires_at))}
      {/if}
    </span>
  {:else if key === "actions" && canChange && yours.has(row.role)}
    <Button
      tone="danger"
      emphasis="quiet"
      aria-label={t.removeLabel(row.name, row.role_name)}
      busy={busy === `${row.account}:${row.role}`}
      onclick={() => onremove?.(row.account, row.role)}
    >
      {busy === `${row.account}:${row.role}` ? t.removing : t.remove}
    </Button>
  {/if}
{/snippet}

{#snippet status()}
  {#if shown}<Badge>{t.count(shown.staff.people.length)}</Badge>{/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status} helpLabel={t.how} {help}>
  {#if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, t.refusedTitle)}
  {:else}
    {#if view.error}
      {@render refusal(view.error, t.changeRefused)}
    {:else if view.done}
      <Notice tone="success" title={t.done[view.done]} live />
    {/if}
    {#if !view.staff.can_change}
      <Notice tone="info" title={t.viewOnly.title}>{t.viewOnly.body}</Notice>
    {/if}
    <Table caption={t.caption} {columns} {rows} rowKey={(row) => `${row.account}:${row.role}`} {cell}>
      {#snippet empty()}
        <Notice tone="info" title={t.empty.title}>{t.empty.body}</Notice>
      {/snippet}
    </Table>
    {#if view.staff.can_change && view.staff.people.length > 0 && giveable.length > 0}
      <Card title={t.give.title} description={t.give.description} headingLevel={2}>
        <form class="form" onsubmit={give}>
          <Select label={t.give.person} options={view.staff.people.map((each) => ({ value: each.account, label: each.name }))} bind:value={person} required />
          <Select label={t.give.role} hint={t.give.roleHint} options={giveable.map((each) => ({ value: each.id, label: each.name }))} bind:value={role} required />
          <Field label={t.give.ends} hint={t.give.endsHint} error={endsError} bind:value={ends} autocomplete="off" inputmode="numeric" />
          <div>
            <Button type="submit" tone="accent" emphasis="solid" busy={busy === "give"}>{busy === "give" ? t.give.giving : t.give.button}</Button>
          </div>
        </form>
      </Card>
    {/if}
    {#if view.staff.can_change}
      <Card title={t.invite.title} description={t.invite.description} headingLevel={2}>
        <div class="invite">
          <Button busy={busy === "invite"} onclick={() => oninvite?.("staff")}>{busy === "invite" ? t.invite.making : t.invite.staff}</Button>
          <Button tone="accent" busy={busy === "invite"} onclick={() => oninvite?.("operator")}>{busy === "invite" ? t.invite.making : t.invite.operator}</Button>
        </div>
        {#if view.made}
          <Notice tone="success" title={t.invite.made(t.invite.roles[view.made.role] ?? view.made.role, view.made.minutes)} live>
            <Code code={view.made.link} copyLabel={t.invite.copy} copiedLabel={t.invite.copied} copyFailedLabel={t.invite.copyFailed} />
          </Notice>
        {/if}
      </Card>
    {/if}
  {/if}
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .when {
    display: block;
    font: var(--cl-type-small);
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
  }

  .invite {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }
</style>
