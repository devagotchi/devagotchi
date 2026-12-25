<!-- DnsDomain: the "Your domain" card of Settings › DNS: who answers the domain's DNS (from its nameservers, as the hub matched them to a provider it knows) and whether the service sets records there, where it is registered and until when, which of the two the service needs when they differ, and the next step with its pages: connect the DNS host (Providers, and the vendor's page where its token is made), or move the nameservers (add the domain at the host, change them at the registrar, connect the host). Draws only: the page reads `dns_domain_get`. -->
<script lang="ts">
  import type { DomainAnswer, DomainLink, DomainNext } from "../../../../../api/generated/dns.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import type { NoticeTone } from "#coldlight/primitives/Notice/Notice.variants.ts";
  import { dns as t } from "./content.ts";
  import type { DomainState } from "./state.ts";

  interface Props {
    domain: DomainState;
  }

  let { domain }: Props = $props();

  const answer = $derived<DomainAnswer | undefined>(domain.kind === "shown" ? domain.answer : undefined);
  const host = $derived(answer?.dns.host ?? null);
  const registration = $derived(answer?.registration);
  const tones: Record<DomainNext, NoticeTone> = {
    ready: "success",
    connect: "info",
    by_hand: "warning",
    move_nameservers: "warning",
    elsewhere: "danger",
    register: "warning",
    unknown: "info",
  };
  const day = (time: string) => time.slice(0, 10);
  const hostState = $derived.by(() => {
    if (!host) return null;
    if (host.in_use) return { tone: "success" as const, words: t.domain.states.inUse };
    if (host.sets_records) return { tone: "success" as const, words: t.domain.states.sets };
    if (host.adapter) return { tone: "warning" as const, words: t.domain.states.byHand };
    return { tone: "neutral" as const, words: t.domain.states.noApi };
  });
</script>

{#snippet out(link: DomainLink)}
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a vendor's own page, from its catalog entry, opened apart -->
  <a class="link" href={link.url} target="_blank" rel="noopener noreferrer">{link.label}</a>
{/snippet}

{#snippet connectActions()}
  {#if answer && host && (answer.next === "connect" || answer.next === "elsewhere")}
    <div class="actions">
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's Providers screen, where the DNS host is connected -->
      <a class="button" href={t.paths.providers} data-connect={host.provider}>{t.domain.connect(host.name)}</a>
      {#if host.connect}{@render out(host.connect)}{/if}
    </div>
  {/if}
{/snippet}

<Card title={answer ? t.domain.title(answer.name) : t.domain.titleLoading}>
  {#if domain.kind === "loading"}
    <p class="muted" role="status">{t.domain.loading}</p>
  {:else if domain.kind === "refused"}
    <Notice tone="warning" title={t.domain.refused}>{domain.error.message}</Notice>
  {:else if answer && registration}
    <div class="stack" data-next={answer.next}>
      <Notice tone={tones[answer.next]} title={t.domain.next[answer.next](host?.name ?? "")}>{answer.message}</Notice>
      {@render connectActions()}

      <dl class="facts">
        <dt>{t.domain.dnsAt}</dt>
        <dd data-host={host?.provider ?? host?.name ?? "none"}>
          {#if host}
            <strong>{host.name}</strong>
            {#if hostState}<Badge tone={hostState.tone}>{hostState.words}</Badge>{/if}
          {:else}
            <span class="muted">{t.domain.notKnown}</span>
          {/if}
        </dd>
        {#if answer.dns.nameservers.length > 0}
          <dt>{t.domain.nameservers}</dt>
          <dd>
            <ul class="servers">
              {#each answer.dns.nameservers as server (server)}<li><Code code={server} display="inline" /></li>{/each}
            </ul>
            {#if answer.dns.from === "registry"}<span class="small">{t.domain.fromRegistry}</span>{/if}
          </dd>
        {/if}
        <dt>{t.domain.registeredAt}</dt>
        <dd data-registrar={registration.registrar?.entry ?? "none"}>
          {#if registration.registrar}
            <strong>{registration.registrar.name}</strong>
            {#if registration.domain && registration.domain !== answer.name}<Code code={registration.domain} display="inline" />{/if}
          {:else}
            <span class="muted">{registration.message || t.domain.notKnown}</span>
          {/if}
        </dd>
        {#if registration.expires}
          <dt>{t.domain.expires}</dt>
          <dd><time datetime={registration.expires}>{day(registration.expires)}</time></dd>
        {/if}
      </dl>

      {#if answer.why_dns_host}
        <div class="why">
          <p class="label">{t.domain.whichOne}</p>
          <p>{answer.why_dns_host}</p>
        </div>
      {/if}

      {#if answer.moving}
        {@const moving = answer.moving}
        <ol class="moves" aria-label={t.domain.moves.label(moving.to_name)}>
          <li data-step="add">
            <span>{t.domain.moves.add(moving.to_name)}</span>
            {#if moving.add}{@render out(moving.add)}{/if}
          </li>
          <li data-step="change">
            <span>{t.domain.moves.change(moving.registrar, moving.to_name)}</span>
            {#if moving.change_at}{@render out(moving.change_at)}{/if}
          </li>
          <li data-step="connect">
            <span>{t.domain.moves.connect(moving.to_name)}</span>
            {#if moving.connect}{@render out(moving.connect)}{/if}
          </li>
        </ol>
      {/if}
    </div>
  {/if}
</Card>

<style>
  .stack {
    display: grid;
    gap: var(--cl-space-s);
  }

  .muted,
  .small {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    font: var(--cl-type-small);
  }

  .link {
    color: var(--cl-color-accent-fg);
    overflow-wrap: anywhere;
  }

  .button {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-s);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-accent-fill);
    color: var(--cl-color-accent-on-fill);
    font-weight: var(--cl-weight-bold);
    text-decoration: none;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-xs) var(--cl-space-s);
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
    overflow-wrap: anywhere;
  }

  .facts dd > * {
    min-inline-size: 0;
  }

  .servers {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .why p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .why .label {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .moves {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding-inline-start: var(--cl-space-m);
  }

  .moves li {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
  }

  @media (width <= 60ch) {
    .facts {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
