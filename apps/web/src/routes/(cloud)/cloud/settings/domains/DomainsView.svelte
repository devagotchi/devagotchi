<!-- DomainsView: Cloud Admin › Settings › Domains (ADR 0011), in the PageShell shape of its neighbours: its name and one plain line; its status (how many parts have a proven name of their own); its main action, Add a name (any ending, or an IP address, with the part it opens at its root), in a dialog; how it works folded away. Then what the last change did or why it was refused; where each part is reached from the name the page is open on (its path on every name, its own name if it has one and whether that name is proven, so its visitors go there); every name and address the service answers to, each with what it opens at its root, where its DNS points and what its certificate is, with Check now and, for a name added here, Remove (confirmed). Staff without service:manage see all of it and change none. Draws only: the page reads and writes. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { CertificateProof, DnsProof, HostAdd, HostView } from "../../../../../api/generated/hosts.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import type { BadgeTone } from "#coldlight/primitives/Badge/Badge.variants.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content } from "../../content.ts";
  import { isPage } from "../../state.ts";
  import { domains as t } from "./content.ts";
  import { PARTS, addOf, provenParts, receives, removable, type DomainsScreenState } from "./state.ts";

  interface Props {
    /** The section's pages, as tabs. */
    nav?: PageNav;
    view: DomainsScreenState;
    onadd?: (input: HostAdd) => void;
    oncheck?: (name: string) => void;
    onremove?: (name: string) => void;
    onretry?: () => void;
    /** Whether the Add a name dialog is open. Bindable. */
    adding?: boolean;
    /** The name whose removal is being confirmed, or none. Bindable. */
    removing?: string | null;
  }

  let { view, nav, onadd, oncheck, onremove, onretry, adding = $bindable(false), removing = $bindable(null) }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view.answer : undefined);
  const busy = $derived(view.kind === "shown" ? view.busy : undefined);
  const locked = $derived(busy !== undefined);
  const owned = $derived(shown ? provenParts(shown) : 0);

  let name = $state("");
  let part = $state("");
  const partOptions = [{ value: "", label: t.list.everyPart }, ...PARTS.map((each) => ({ value: each, label: t.parts[each]?.name ?? each }))];

  function add(event: SubmitEvent) {
    event.preventDefault();
    if (name.trim() === "") return;
    adding = false;
    onadd?.(addOf(name, part));
    name = "";
    part = "";
  }

  function confirmRemove() {
    const which = removing;
    removing = null;
    if (which) onremove?.(which);
  }

  const dnsTones: Record<DnsProof, BadgeTone> = { unchecked: "neutral", here: "success", elsewhere: "danger", missing: "warning", unknown: "neutral" };
  const certificateTones: Record<CertificateProof, BadgeTone> = { unchecked: "neutral", valid: "success", untrusted: "warning", failed: "danger" };
  const partName = (key: string | null) => (key === null ? t.list.everyPart : (t.parts[key]?.name ?? key));

  const columns = [
    { key: "name", label: t.list.columns.name },
    { key: "part", label: t.list.columns.part },
    { key: "dns", label: t.list.columns.dns },
    { key: "certificate", label: t.list.columns.certificate },
    { key: "actions", label: t.list.columns.actions, align: "end" as const },
  ];
</script>

{#snippet status()}
  {#if shown}<Badge tone={owned > 0 ? "success" : "neutral"}>{t.status(owned, shown.parts.length)}</Badge>{/if}
{/snippet}

{#snippet action()}
  {#if shown?.can_change}
    <Button tone="accent" emphasis="solid" busy={busy?.action === "add"} disabled={locked} onclick={() => (adding = true)}>
      {busy?.action === "add" ? t.add.adding : t.add.open}
    </Button>
  {/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

{#snippet refusal(error: ApiError)}
  <Notice tone="danger" title={t.refusals[error.code]?.title ?? content.changeRefused} live>
    {error.message}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== t.paths.here && error.next !== "/"}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a page the hub names in its refusal (its sign-in), loaded in full -->
        <a class="link" href={error.next} data-sveltekit-reload>{content.goNext}</a>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet cell(row: HostView, key: string)}
  {#if key === "name"}
    <div class="name" data-name={row.name}>
      <Code code={row.name} display="inline" />
      {#if row.kind === "address"}<Badge>{t.list.address}</Badge>{/if}
      {#if row.here}<Badge tone="accent">{t.list.here}</Badge>{/if}
      <span class="muted">{t.source[row.source]}</span>
    </div>
  {:else if key === "part"}
    <div class="part">
      <span>{partName(row.part)}</span>
      {#if row.part !== null}
        <Badge tone={receives(row) ? "success" : "pending"}>{receives(row) ? t.where.proven : t.where.waiting}</Badge>
      {/if}
    </div>
  {:else if key === "dns"}
    <Badge tone={dnsTones[row.dns]}>{t.dns[row.dns]}</Badge>
  {:else if key === "certificate"}
    <div class="proof">
      <Badge tone={certificateTones[row.certificate]}>{t.certificate[row.certificate]}</Badge>
      <span class="muted">{row.checked_at === null ? t.list.never : t.list.checked(content.time(row.checked_at))}</span>
      {#if row.message}<span class="why">{row.message}</span>{/if}
    </div>
  {:else if key === "actions" && shown?.can_change}
    <div class="actions">
      <Button busy={busy?.action === "check" && busy.name === row.name} disabled={locked} onclick={() => oncheck?.(row.name)}>
        {busy?.action === "check" && busy.name === row.name ? t.list.checking : t.list.check}
      </Button>
      {#if removable(row)}
        <Button tone="danger" emphasis="quiet" busy={busy?.action === "remove" && busy.name === row.name} disabled={locked} onclick={() => (removing = row.name)}>
          {busy?.action === "remove" && busy.name === row.name ? t.list.removing : t.list.remove}
        </Button>
      {/if}
    </div>
  {/if}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status} {action} helpLabel={content.how} {help}>
  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code]?.title ?? content.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        {#if isPage(view.error.next) && view.error.next !== t.paths.here && view.error.next !== "/"}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a page the hub names in its refusal (its sign-in), loaded in full -->
          <a class="link" href={view.error.next} data-sveltekit-reload>{content.goNext}</a>
        {/if}
        <Button onclick={onretry}>{content.retry}</Button>
      {/snippet}
    </Notice>
  {:else if view.kind === "shown" && shown}
    {#if view.error}
      {@render refusal(view.error)}
    {/if}
    {#if view.recorded}
      <Notice tone="success" title={t.recorded} live>{view.recorded}</Notice>
    {/if}
    {#if !shown.can_change}
      <Notice tone="info" title={content.staffOnly.title}>{content.staffOnly.needs("service:manage")}</Notice>
    {/if}

    <Card title={t.where.title} description={t.where.description}>
      <ul class="parts" aria-label={t.where.title}>
        {#each shown.parts as each (each.part)}
          <li class="where" data-part={each.part}>
            <div class="head">
              <strong>{t.parts[each.part]?.name ?? each.part}</strong>
              <span class="muted">{t.parts[each.part]?.help ?? ""}</span>
            </div>
            <p class="plain">
              <Code code={each.url + (each.path === "/" ? "/" : each.path)} display="inline" />
              <span class="muted">{t.where.path(each.path)}</span>
            </p>
            <p class="plain">
              {#if each.name}
                <span>{t.where.own(each.name)}</span>
                <Badge tone={each.proven ? "success" : "pending"}>{each.proven ? t.where.proven : t.where.waiting}</Badge>
              {:else}
                <span class="muted">{t.where.none}</span>
              {/if}
            </p>
          </li>
        {/each}
      </ul>
    </Card>

    <Card title={t.list.title} description={t.list.spaces(shown.space_domains)}>
      <Table caption={t.list.caption} captionHidden {columns} rows={shown.names} rowKey={(row) => row.name} {cell} />
    </Card>
  {/if}
</PageShell>

{#if shown?.can_change}
  <Dialog open={adding} title={t.add.title} description={t.add.description} closeLabel={t.add.cancel} onclose={() => (adding = false)}>
    <form class="add" id="add-name" onsubmit={add}>
      <Field label={t.add.name} hint={t.add.nameHint} bind:value={name} required autocomplete="off" spellcheck={false} />
      <Select label={t.add.part} hint={t.add.partHint} options={partOptions} bind:value={part} />
    </form>
    {#snippet actions()}
      <Button onclick={() => (adding = false)}>{t.add.cancel}</Button>
      <Button type="submit" form="add-name" tone="accent" emphasis="solid" disabled={name.trim() === ""}>{t.add.submit}</Button>
    {/snippet}
  </Dialog>
{/if}

{#if shown}
  <Dialog
    open={removing !== null}
    title={t.removeConfirm.title(removing ?? "")}
    closeLabel={t.removeConfirm.cancel}
    tone="danger"
    onclose={() => (removing = null)}
  >
    <p class="plain">{t.removeConfirm.body}</p>
    {#snippet actions()}
      <Button onclick={() => (removing = null)}>{t.removeConfirm.cancel}</Button>
      <Button tone="danger" emphasis="solid" onclick={confirmRemove}>{t.removeConfirm.confirm}</Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .help {
    margin: 0;
  }

  .plain {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .parts {
    display: grid;
    gap: var(--cl-space-s);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .where {
    display: grid;
    gap: var(--cl-space-3xs);
    padding-block-end: var(--cl-space-s);
    border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
  }

  .head,
  .name,
  .part,
  .proof {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    min-inline-size: 0;
  }

  .why {
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--cl-space-xs);
  }

  .add {
    display: grid;
    gap: var(--cl-space-s);
  }

  .link {
    color: var(--cl-color-accent-fg);
  }
</style>
