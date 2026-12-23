<!-- AddressView: a space's addresses, its username and its own domain, step by step, in each state the screen can be in. Its own domain is not shown at all while the one answer has `tenancy.own_domains` off (`ownDomains`). -->
<script lang="ts">
  import type { ApiError } from "../../../../api/call.ts";
  import type { AddressAnswer, DomainRecord, DomainView, RecordState } from "../../../../api/generated/tenancy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import { content } from "./content.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";

  export type AddressState =
    | { kind: "loading" }
    | { kind: "refused"; error: ApiError }
    | {
        kind: "ready";
        address: AddressAnswer;
        /** What runs now: `add`, `take`, or `<action>:<domain>`. */
        busy?: string;
        /** The last change's refusal, and the domain it was about. */
        error?: ApiError;
        on?: string;
      };

  interface Props {
    view: AddressState;
    ontake?: (label: string, suffix: string) => void;
    onadd?: (domain: string, replaces?: string) => void;
    oncheck?: (domain: string) => void;
    onset?: (domain: string, connection: string, replace: boolean) => void;
    onremove?: (domain: string) => void;
    onretry?: () => void;
    onnext?: (path: string) => void;
    /** Whether a domain of their own is on for this person (the one answer's `tenancy.own_domains`). */
    ownDomains?: boolean;
  }

  let { view, ontake, onadd, oncheck, onset, onremove, onretry, onnext, ownDomains = true }: Props = $props();

  let label = $state("");
  let suffix = $state<string | undefined>(undefined);
  let domain = $state("");
  let instead = $state("");
  // The connection a record set was refused with because records were in the way.
  let tried = $state<Record<string, string>>({});

  const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");
  const tone = (state: RecordState) =>
    state === "right" ? "success" : state === "wrong" ? "danger" : state === "unchecked" ? "neutral" : "warning";
  const busy = (key: string) => view.kind === "ready" && view.busy === key;
  const errorOn = (key: string) => (view.kind === "ready" && view.on === key ? view.error : undefined);
  const live = $derived(view.kind === "ready" ? view.address.domains.domains.filter((d) => d.live) : []);
  const first = $derived(live[0]);

  function set(name: string, connection: string, replace: boolean) {
    tried[name] = connection;
    onset?.(name, connection, replace);
  }
</script>

{#snippet refusal(error: ApiError)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? content.refusedTitle} live>
    {error.message}{#if error.next && !isPage(error.next)}&nbsp;{error.next}{/if}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== content.paths.here}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>
          {content.refusals[error.code]?.action ?? content.goNext}
        </Button>
      {:else if onretry && error.code === "issuer_unavailable"}
        <Button onclick={onretry}>{content.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet record(entry: DomainRecord)}
  <li class="record">
    <div class="head">
      <span class="purpose">{content.purposes[entry.purpose]}</span>
      <Badge tone={tone(entry.state)}>{content.states[entry.state]}</Badge>
    </div>
    <dl class="parts">
      <dt>{content.record.type}</dt>
      <dd><Code code={entry.type} display="inline" /></dd>
      <dt>{content.record.name}</dt>
      <dd><Code code={entry.name} copyLabel={content.copy} copiedLabel={content.copied} copyFailedLabel={content.copyFailed} /></dd>
      <dt>{content.record.value}</dt>
      <dd><Code code={entry.value} copyLabel={content.copy} copiedLabel={content.copied} copyFailedLabel={content.copyFailed} /></dd>
    </dl>
    {#if entry.found.length > 0 && entry.state !== "right"}
      <p class="note">{content.record.found(entry.found)}</p>
    {/if}
  </li>
{/snippet}

{#snippet domainCard(entry: DomainView, connections: AddressAnswer["domains"]["connections"])}
  <Card title={entry.domain}>
    {#snippet actions()}
      <Badge tone={entry.live ? "success" : "pending"}>{entry.live ? content.domains.live : content.domains.waiting}</Badge>
    {/snippet}
    {#if entry.live}
      <Notice tone="success" title={content.domains.live}>{content.domains.liveNote(entry.domain)}</Notice>
    {/if}
    {#if entry.replaces}<p class="note">{content.domains.replaces(entry.replaces)}</p>{/if}
    {@const error = errorOn(entry.domain)}
    {#if error}
      {@render refusal(error)}
      {@const connection = tried[entry.domain]}
      {#if error.code === "records_in_the_way" && connection}
        <Button tone="danger" busy={busy(`set:${entry.domain}`)} onclick={() => set(entry.domain, connection, true)}>
          {content.domains.replaceRecords}
        </Button>
      {/if}
    {/if}
    <h3 class="step">{content.domains.step1}</h3>
    <p class="note">{content.domains.step1Intro}</p>
    <ul class="records" aria-label={content.domains.step1}>
      {#each entry.records as item (item.type)}{@render record(item)}{/each}
    </ul>
    {#if connections.length > 0}
      <div class="set">
        <h4 class="label">{content.domains.setTitle}</h4>
        {#each connections as connection (connection.name)}
          <p class="note">{content.domains.setIntro(connection.provider)}</p>
          <Button busy={busy(`set:${entry.domain}`)} onclick={() => set(entry.domain, connection.name, false)}>
            {content.domains.set(connection.name)}
          </Button>
        {/each}
      </div>
    {/if}
    <h3 class="step">{content.domains.step2}</h3>
    <p class="note">{content.domains.step2Intro}</p>
    {#if entry.message}<p class="message" role="status">{entry.message}</p>{/if}
    {#if entry.checked_at}<p class="note">{content.domains.checkedAt(new Date(entry.checked_at).toLocaleString())}</p>{/if}
    <div class="actions">
      <Button tone="accent" emphasis="solid" busy={busy(`check:${entry.domain}`)} onclick={() => oncheck?.(entry.domain)}>
        {content.domains.check}
      </Button>
      <Button tone="danger" emphasis="quiet" busy={busy(`remove:${entry.domain}`)} onclick={() => onremove?.(entry.domain)}>
        {content.domains.remove}
      </Button>
    </div>
    <p class="note">{content.domains.removeNote}</p>
  </Card>
{/snippet}

{#snippet help()}
  {#each content.help as line, index (index)}<p class="note">{line}</p>{/each}
{/snippet}

<PageShell title={content.title} summary={content.summary} helpLabel={content.how} {help} width="reading">
  {#if view.kind === "loading"}
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error)}
  {:else}
    {@const address = view.address}
    <Card title={content.connect.title} description={content.connect.intro}>
      <ul class="addresses" aria-label={content.connect.title}>
        {#each address.addresses as row (row.host)}
          <li class="row">
            <Badge tone={row.kind === "custom" ? "accent" : "neutral"}>{content.kinds[row.kind]}</Badge>
            <Code code={row.mcp} copyLabel={content.copy} copiedLabel={content.copied} copyFailedLabel={content.copyFailed} />
          </li>
        {/each}
      </ul>
    </Card>

    {#if address.username.state !== "not_offered"}
      <Card title={content.username.title} description={content.username.intro}>
        {#if address.username.state === "full" && address.username.held}
          <p>{content.username.held(address.username.held)}</p>
        {:else if address.username.state === "paid"}
          <Notice tone="info" title={content.username.title}>
            {content.username.paid}
            {#snippet next()}
              {#if address.username.plans}
                <Button onclick={() => onnext?.(address.username.plans as string)}>{content.domains.plans}</Button>
              {/if}
            {/snippet}
          </Notice>
        {:else}
          {#if view.on === "take" && view.error}{@render refusal(view.error)}{/if}
          <form class="form" onsubmit={(event) => { event.preventDefault(); ontake?.(label.trim(), suffix ?? address.username.suffixes[0] ?? ""); }}>
            <Field label={content.username.label} hint={content.username.hint} bind:value={label} required autocapitalize="none" autocomplete="off" spellcheck={false} />
            {#if address.username.suffixes.length > 1}
              <Select
                label={content.username.suffix}
                options={address.username.suffixes.map((value) => ({ value, label: value }))}
                bind:value={suffix}
              />
            {/if}
            <Button type="submit" tone="accent" emphasis="solid" busy={busy("take")}>{content.username.take}</Button>
          </form>
        {/if}
      </Card>
    {/if}

    {#if !ownDomains}
      <!-- Off for this person (a release flag): no part of it is shown. -->
    {:else if address.domains.state === "not_available"}
      <!-- The engine says it is not finished for this hub yet (its flag): said plainly, nothing to fill in. -->
      <Card title={content.domains.title} description={content.domains.intro}>
        <Notice tone="info" title={content.domains.notAvailable}>{content.domains.notAvailableBody}</Notice>
      </Card>
    {:else if address.domains.state !== "not_offered"}
      <Card title={content.domains.title} description={content.domains.intro}>
        {#if address.domains.state === "paid"}
          <Notice tone="info" title={content.domains.title}>
            {content.domains.paid}
            {#snippet next()}
              {#if address.domains.plans}
                <Button onclick={() => onnext?.(address.domains.plans as string)}>{content.domains.plans}</Button>
              {/if}
            {/snippet}
          </Notice>
        {:else}
          {#if view.on === "add" && view.error}{@render refusal(view.error)}{/if}
          {#if address.domains.state === "open"}
            <form class="form" onsubmit={(event) => { event.preventDefault(); onadd?.(domain.trim()); }}>
              <Field label={content.domains.label} hint={content.domains.hint} bind:value={domain} required autocapitalize="none" autocomplete="off" spellcheck={false} inputmode="url" />
              <Button type="submit" tone="accent" emphasis="solid" busy={busy("add")}>{content.domains.add}</Button>
            </form>
          {:else if first}
            <p class="note">{content.domains.full(address.domains.limit ?? live.length)}</p>
            <form class="form" onsubmit={(event) => { event.preventDefault(); onadd?.(instead.trim(), first.domain); }}>
              <Field label={content.domains.replaceLabel(first.domain)} hint={content.domains.hint} bind:value={instead} required autocapitalize="none" autocomplete="off" spellcheck={false} inputmode="url" />
              <Button type="submit" busy={busy("add")}>{content.domains.replace}</Button>
            </form>
          {:else}
            <p class="note">{content.domains.full(address.domains.limit ?? 0)}</p>
          {/if}
        {/if}
      </Card>
      {#each address.domains.domains as entry (entry.domain)}
        {@render domainCard(entry, address.domains.connections)}
      {/each}
    {/if}
  {/if}
</PageShell>

<style>
  .addresses,
  .records {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row,
  .record {
    display: grid;
    gap: var(--cl-space-2xs);
    min-inline-size: 0;
  }

  .record {
    padding: var(--cl-space-xs);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--cl-space-2xs);
  }

  .purpose,
  .label,
  .step {
    margin: 0;
    font: var(--cl-type-label);
  }

  .step {
    margin-block-start: var(--cl-space-xs);
  }

  .parts {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--cl-space-3xs);
    margin: 0;
  }

  .parts dt {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .parts dd {
    margin: 0;
    min-inline-size: 0;
  }

  .note,
  .message {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .message {
    color: var(--cl-color-fg-default);
  }

  .form,
  .set,
  .actions {
    display: grid;
    gap: var(--cl-space-xs);
    justify-items: start;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
  }

  @media (width > 80ch) {
    .parts {
      grid-template-columns: max-content minmax(0, 1fr);
      column-gap: var(--cl-space-s);
      align-items: center;
    }
  }
</style>
