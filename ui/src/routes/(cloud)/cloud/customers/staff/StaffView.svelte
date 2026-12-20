<!-- StaffView: everyone who helps run the hosted hub, with their role and who gave it; an operator makes a one-time staff or operator link (shown once, to copy) and takes a role away, staff only see. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { StaffRow } from "../../../../../api/generated/tenancy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import { content } from "../../content.ts";
  import { isPage, type ConsoleState } from "../../state.ts";

  interface Props {
    view: ConsoleState;
    /** Makes a one-time link that gives `role` (`staff` or `operator`). */
    oninvite?: (role: string) => void;
    /** Takes `role` from `account`. */
    onremove?: (account: string, role: string) => void;
    /** Reads the console again. */
    onretry?: () => void;
    /** Goes to a page a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, oninvite, onremove, onretry, onnext }: Props = $props();

  const t = content.staff;
  const columns = [
    { key: "who", label: t.columns.who },
    { key: "role", label: t.columns.role },
    { key: "by", label: t.columns.by },
    { key: "since", label: t.columns.since },
    { key: "actions", label: t.columns.actions },
  ];
  const canChange = $derived(view.kind === "shown" && view.console.can_change);
  const busy = $derived(view.kind === "shown" ? view.busy : undefined);
  const roleName = (role: string) => t.roles[role] ?? role;
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? title} live>
    {error.message}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== content.paths.staff && error.next !== content.paths.customers}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>{content.refusals[error.code]?.action ?? content.goNext}</Button>
      {:else if onretry}
        <Button onclick={onretry}>{content.refusals[error.code]?.action ?? content.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet cell(row: StaffRow, key: string)}
  {#if key === "who"}
    {row.name}{#if row.you}&nbsp;<Badge tone="accent">{t.you}</Badge>{/if}
  {:else if key === "role"}
    <Badge tone={row.role === "operator" ? "accent" : "neutral"}>{roleName(row.role)}</Badge>
  {:else if key === "by"}
    {row.granted_by === "server" ? t.server : row.granted_by}
  {:else if key === "since"}
    {content.time(row.granted_at)}
  {:else if key === "actions" && canChange}
    <Button
      tone="danger"
      emphasis="quiet"
      aria-label={t.removeLabel(row.name, roleName(row.role))}
      busy={busy === `${row.account}:${row.role}`}
      onclick={() => onremove?.(row.account, row.role)}
    >
      {busy === `${row.account}:${row.role}` ? t.removing : t.remove}
    </Button>
  {/if}
{/snippet}

<section class="console">
  <h1 class="title">{content.title}</h1>
  <p class="intro">{content.intro}</p>

  {#if view.kind === "loading"}
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, content.refusedTitle)}
  {:else}
    {#if view.error}
      {@render refusal(view.error, content.changeRefused)}
    {/if}
    {#if !view.console.can_change}
      <Notice tone="info" title={content.staffOnly.title}>{content.staffOnly.needs("customers:manage")}</Notice>
    {/if}
    <Table caption={t.caption} {columns} rows={view.console.staff} rowKey={(row) => `${row.account}:${row.role}`} {cell}>
      {#snippet empty()}
        <Notice tone="info" title={t.empty.title}>{t.empty.body}</Notice>
      {/snippet}
    </Table>
    {#if view.console.can_change}
      <Card title={content.invite.title} description={content.invite.description} headingLevel={2}>
        <div class="invite">
          <Button busy={busy === "invite"} onclick={() => oninvite?.("staff")}>{busy === "invite" ? content.invite.making : content.invite.staff}</Button>
          <Button tone="accent" busy={busy === "invite"} onclick={() => oninvite?.("operator")}>{busy === "invite" ? content.invite.making : content.invite.operator}</Button>
        </div>
        {#if view.made}
          <Notice tone="success" title={content.invite.made(roleName(view.made.role), view.made.minutes)} live>
            <Code code={view.made.link} copyLabel={content.invite.copy} copiedLabel={content.invite.copied} copyFailedLabel={content.invite.copyFailed} />
          </Notice>
        {/if}
      </Card>
    {/if}
  {/if}
</section>

<style>
  .console {
    display: grid;
    gap: var(--cl-space-s);
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .title {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .intro {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .invite {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }
</style>
