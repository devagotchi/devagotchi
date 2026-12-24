<!-- DnsView: Cloud Admin › Settings › DNS. At the top, the state in one line (then, when given, where the domain lives: DnsDomain) (every address right, how many need a change, or why the provider could not be read, with its next step), and the one main action, Fix; then where the records are kept (the provider, the domain and whether its nameservers point there yet, this server's address); then each of the service's addresses: what it is for, its state, what it points at now and what it should, and for one that points elsewhere why, and that fixing it replaces that record. Fix, for all or one, opens a confirmation listing every change exactly, with a box to tick for each replacement (none ticked until chosen); while it runs, its steps fill in as the hub takes them (DnsSteps); after it, what changed and what was left with why, and every step, over the new answer. Staff see all of it and change none. Draws only: the page reads and writes. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { DnsFix, DnsHost, DnsRecord, DnsState } from "../../../../../api/generated/dns.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import type { BadgeTone } from "#coldlight/primitives/Badge/Badge.variants.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Checkbox from "#coldlight/primitives/Checkbox/Checkbox.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import type { NoticeTone } from "#coldlight/primitives/Notice/Notice.variants.ts";
  import { content } from "../../content.ts";
  import { isPage } from "../../state.ts";
  import { dns as t } from "./content.ts";
  import DnsDomain from "./DnsDomain.svelte";
  import DnsSteps from "./DnsSteps.svelte";
  import { READING_NEXT, canFix, changesMade, fixOf, needingFix, statusOf, takes, type DnsScreenState, type DnsStatus, type DomainState } from "./state.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";

  interface Props {
    /** The section's pages, as tabs. */
    nav?: PageNav;
    view: DnsScreenState;
    /** Where the service's domain lives: its DNS host and its registrar (`DnsDomain`). */
    domain?: DomainState;
    /** Sends a fix: the hosts the confirmation listed and the replacements ticked among them. */
    onfix?: (input: DnsFix) => void;
    /** Reads the records again, as the person asked. */
    oncheck?: () => void;
    onretry?: () => void;
    /** Which fix is being confirmed: `all`, one host's name, or none. Bindable. */
    confirming?: "all" | string | null;
  }

  let { view, domain, nav, onfix, oncheck, onretry, confirming = $bindable(null) }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view.answer : undefined);
  const busy = $derived(view.kind === "shown" ? view.busy : undefined);
  const locked = $derived(busy !== undefined);
  const status = $derived(shown ? statusOf(shown) : undefined);
  const fixable = $derived(shown ? canFix(shown) : false);
  const needing = $derived(shown ? needingFix(shown) : []);
  const providerName = $derived(shown?.provider?.provider_name ?? "");

  /** The hosts the confirmation lists, and the replacements ticked in it (none until chosen). */
  const scope = $derived(confirming === "all" ? needing : needing.filter((host) => host.host === confirming));
  let replacing = $state<Record<string, boolean>>({});
  const planned = $derived(changesMade(scope, replacing));

  function open(which: "all" | string) {
    replacing = {};
    confirming = which;
  }

  function send() {
    const input = fixOf(scope, replacing);
    confirming = null;
    onfix?.(input);
  }

  const roleOf = (host: DnsHost) => t.roles[host.role] ?? { name: host.role, help: "" };
  const stateTones: Record<DnsState, BadgeTone> = { right: "success", missing: "warning", elsewhere: "danger" };
  const lineTones: Record<DnsStatus["kind"], NoticeTone> = {
    right: "success",
    change: "warning",
    no_names: "info",
    no_address: "warning",
    no_provider: "info",
    not_supported: "info",
    no_zone: "warning",
    refused: "danger",
    failed: "danger",
  };

  /** The one line's title: what the answer says, in a few words; the hub's message follows it. */
  const title = $derived.by(() => {
    if (!status) return "";
    if (status.kind === "right") return t.status.right(status.of);
    if (status.kind === "change") return t.status.change(status.wrong, status.of);
    return t.status[status.kind];
  });
  /** What follows the title: with the records read, what to do; otherwise the hub's message, why they were not. */
  const body = $derived.by(() => {
    if (!status || !shown) return "";
    if (status.kind === "right") return t.read.right;
    if (status.kind === "change") return t.read.change(providerName);
    return shown.message;
  });
  /** Where the reading's next step is, when it is a page of this service. */
  const next = $derived(status && status.kind !== "right" && status.kind !== "change" ? READING_NEXT[status.kind] : null);
  const zoneActive = $derived(shown?.zone?.status === "active");
</script>

{#snippet refusal(error: ApiError)}
  <Notice tone="danger" title={t.refusals[error.code]?.title ?? content.changeRefused} live>
    {error.message}{#if error.next && !isPage(error.next)}&nbsp;{error.next}{/if}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== t.paths.here}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a page the hub names in its refusal (its sign-in, Providers), loaded in full -->
        <a class="link" href={error.next} data-sveltekit-reload>{content.goNext}</a>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet records(list: DnsRecord[], none: string)}
  {#if list.length === 0}
    <span class="muted">{none}</span>
  {:else}
    <ul class="records">
      {#each list as each, index (index)}
        <li class="record" data-type={each.type} data-proxied={each.proxied}>
          <Badge>{each.type}</Badge>
          <Code code={each.content} display="inline" />
          {#if each.proxied}<Badge tone="warning">{t.hosts.proxied}</Badge>{/if}
        </li>
      {/each}
    </ul>
  {/if}
{/snippet}

{#snippet lineActions()}
  {#if fixable && needing.length > 0}
    <Button tone="accent" emphasis="solid" busy={busy === "fix"} disabled={locked} onclick={() => open("all")}>
      {busy === "fix" ? t.fixing : t.fixAll(needing.length)}
    </Button>
  {/if}
  {#if next === "providers" && status}
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's Providers screen, where a DNS provider is connected -->
    <a class="link" href={t.paths.providers}>{t.next[status.kind]}</a>
  {/if}
  <Button busy={busy === "check"} disabled={locked} onclick={oncheck}>{busy === "check" ? t.checking : t.check}</Button>
{/snippet}

{#snippet providerActions()}
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's Providers screen, where the DNS provider in use is chosen -->
  <a class="link" href={t.paths.providers}>{t.provider.change}</a>
{/snippet}

{#snippet help()}
  <p class="muted">{t.help}</p>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} helpLabel={content.how} {help}>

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
  {:else if view.kind === "shown" && shown && status}
    {#if view.stale}
      <Notice tone="warning" title={t.stale.title} live>
        {view.stale.message}
        {t.stale.body(content.time(view.at))}
        {#snippet next()}
          <Button onclick={oncheck}>{content.retry}</Button>
        {/snippet}
      </Notice>
    {/if}

    <div class="status" data-status={status.kind}>
      <Notice tone={lineTones[status.kind]} {title} next={lineActions}>{body}</Notice>
    </div>

    {#if view.error}
      {@render refusal(view.error)}
    {/if}

    {#if view.fixed}
      {@const made = view.fixed.changed}
      <Notice tone={made.length > 0 ? "success" : "info"} title={t.fixed.changed(made.length)} live>
        {#if made.length > 0}
          <ul class="results" aria-label={t.fixed.changedLabel}>
            {#each made as done, index (index)}
              <li class="result" data-host={done.host}><Code code={done.host} display="inline" /><span>{t.change(done.change)}</span></li>
            {/each}
          </ul>
          <p class="plain">{t.fixed.recorded}</p>
        {/if}
      </Notice>
      {#if view.fixed.left.length > 0}
        <Notice tone="warning" title={t.fixed.left(view.fixed.left.length)} live>
          <ul class="results" aria-label={t.fixed.leftLabel}>
            {#each view.fixed.left as left (left.host)}
              <li class="result" data-host={left.host}><Code code={left.host} display="inline" /><span>{left.why}</span></li>
            {/each}
          </ul>
        </Notice>
      {/if}
    {/if}

    {#if view.steps && (view.steps.length > 0 || busy === "fix")}
      <DnsSteps steps={view.steps} running={busy === "fix"} />
    {/if}

    {#if !shown.can_change}
      <Notice tone="info" title={content.staffOnly.title}>{content.staffOnly.needs("service:manage")}</Notice>
    {/if}

    {#if domain}<DnsDomain {domain} />{/if}

    <Card title={t.provider.title} actions={providerActions}>
      <div class="stack">
        <dl class="facts">
          <dt>{t.provider.name}</dt>
          <dd data-provider={shown.provider?.provider ?? "none"}>
            {#if shown.provider}
              <span>{shown.provider.provider_name}</span>
              {#if shown.provider.label !== shown.provider.provider_name}<span class="muted">{shown.provider.label}</span>{/if}
            {:else}
              <span class="muted">{t.provider.none}</span>
            {/if}
          </dd>
          {#if shown.zone}
            <dt>{t.provider.domain}</dt>
            <dd data-zone={shown.zone.status}>
              <Code code={shown.zone.name} display="inline" />
              <Badge tone={zoneActive ? "success" : shown.zone.status === "pending" ? "warning" : "neutral"}>
                {t.provider.zoneStates[shown.zone.status] ?? shown.zone.status}
              </Badge>
            </dd>
          {/if}
          <dt>{t.provider.address}</dt>
          <dd>
            {#if shown.address.ipv4}<Code code={shown.address.ipv4} display="inline" />{:else}<span class="muted">{t.provider.unknown}</span>{/if}
            {#if shown.address.ipv6}<Code code={shown.address.ipv6} display="inline" />{/if}
          </dd>
          <dt>{t.provider.read}</dt>
          <dd><time datetime={new Date(view.at * 1000).toISOString()}>{content.time(view.at)}</time></dd>
        </dl>
        {#if shown.zone && !zoneActive && shown.zone.status === "pending"}
          <Notice tone="warning" title={t.provider.zoneStates.pending ?? shown.zone.status}>{t.provider.pending(providerName)}</Notice>
        {/if}
      </div>
    </Card>

    <Card title={t.hosts.title}>
      <List items={shown.hosts} key={(host) => host.host} label={t.hosts.label}>
        {#snippet item(host)}
          <div class="host" data-host={host.host} data-state={host.state ?? "unread"}>
            <div class="head">
              <div class="name">
                <strong>{roleOf(host).name}</strong>
                <Code code={host.host} display="inline" />
              </div>
              {#if host.state}
                <Badge tone={stateTones[host.state]}>{t.states[host.state]}</Badge>
              {:else}
                <Badge>{t.unread}</Badge>
              {/if}
            </div>
            {#if roleOf(host).help}<p class="small">{roleOf(host).help}</p>{/if}
            <dl class="facts">
              {#if host.state !== null}
                <dt>{t.hosts.now}</dt>
                <dd>{@render records(host.now, t.hosts.nothing)}</dd>
              {/if}
              <dt>{t.hosts.want}</dt>
              <dd>{@render records(host.want, t.provider.unknown)}</dd>
            </dl>
            {#if host.why}<p class="why">{host.why}</p>{/if}
            {#if host.needs_replace}<p class="replaces">{t.hosts.replaces(host.host)}</p>{/if}
            {#if fixable && host.plan.length > 0}
              <div class="actions">
                <Button disabled={locked} aria-label={t.hosts.fixLabel(host.host)} onclick={() => open(host.host)}>{t.hosts.fix}</Button>
              </div>
            {/if}
          </div>
        {/snippet}
        {#snippet empty()}
          <p class="muted">{t.hosts.empty}</p>
        {/snippet}
      </List>
    </Card>
  {/if}
</PageShell>

{#if shown && fixable && scope.length > 0}
  <Dialog
    open={confirming !== null}
    title={t.confirm.title(scope.length)}
    description={t.confirm.description(providerName, shown.zone?.name ?? "")}
    closeLabel={t.confirm.close}
    onclose={() => (confirming = null)}
  >
    <ol class="planned" aria-label={t.confirm.label}>
      {#each scope as host (host.host)}
        {@const taken = takes(host, replacing)}
        <li class="entry" data-host={host.host} data-taken={taken}>
          <p class="name">
            <strong>{roleOf(host).name}</strong>
            <Code code={host.host} display="inline" />
          </p>
          <ul class="changes">
            {#each host.plan as each, index (index)}
              <li data-action={each.action}>{t.change(each)}</li>
            {/each}
          </ul>
          {#if host.needs_replace}
            <Checkbox
              label={t.confirm.replace(host.host)}
              hint={t.confirm.replaceHint(host.why, host.host)}
              checked={replacing[host.host] === true}
              onchange={(on) => (replacing[host.host] = on)}
            />
            {#if !taken}<p class="small">{t.confirm.leftUnless}</p>{/if}
          {/if}
        </li>
      {/each}
    </ol>
    {#if planned === 0}<p class="small" role="status">{t.confirm.nothing}</p>{/if}
    {#snippet actions()}
      <Button onclick={() => (confirming = null)}>{t.confirm.cancel}</Button>
      <Button tone="accent" emphasis="solid" disabled={planned === 0} onclick={send}>{t.confirm.go(planned)}</Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .plain {
    margin: var(--cl-space-2xs) 0 0;
  }

  .stack {
    display: grid;
    gap: var(--cl-space-s);
  }

  .link {
    align-self: center;
    color: var(--cl-color-accent-fg);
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
    align-items: center;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    margin: 0;
    min-inline-size: 0;
  }

  .records,
  .changes,
  .results {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .record {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    min-inline-size: 0;
  }

  .result {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
  }

  .result,
  .changes li {
    overflow-wrap: anywhere;
  }

  .host {
    display: grid;
    gap: var(--cl-space-2xs);
    min-inline-size: 0;
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--cl-space-2xs) var(--cl-space-s);
  }

  .name {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    margin: 0;
    min-inline-size: 0;
  }

  .why,
  .replaces {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .replaces {
    color: var(--cl-color-warning-fg);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }

  .planned {
    display: grid;
    gap: var(--cl-space-s);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .entry {
    display: grid;
    gap: var(--cl-space-2xs);
    padding-block-end: var(--cl-space-s);
    border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
  }

  .entry[data-taken="false"] .changes {
    color: var(--cl-color-fg-muted);
  }
</style>
