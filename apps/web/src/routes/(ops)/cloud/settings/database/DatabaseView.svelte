<!-- DatabaseView: Cloud Admin › Settings › Database. At the top, how the database stands in four figures (its size, the connections in use against the server's limit, how fast it answered, its PostgreSQL); then search by meaning: pgvector's version, or why the database has none, what to do and what is turned off without it; then the connections, the server, and how far each set of changes has taken the tables, with the extensions folded away; then what is kept locked: every secret by what it is, what it is for, the part of the service that keeps it, when it was saved and its last characters, never its value, the name it is sealed under and its table one step away. The two reads stand on their own. Draws only: the page reads. -->
<script lang="ts">
  import type { Installed, Sealed } from "../../../../../api/generated/database.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import type { BadgeTone } from "#coldlight/primitives/Badge/Badge.variants.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Meter from "#coldlight/primitives/Meter/Meter.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import StatTile from "#coldlight/primitives/StatTile/StatTile.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content } from "../../content.ts";
  import { database as t } from "./content.ts";
  import { crowded, standing, vectorOf, type DatabaseState, type VaultState } from "./state.ts";

  interface Props {
    view: DatabaseState;
    vault: VaultState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    onretry?: () => void;
  }

  let { view, vault, nav, onretry }: Props = $props();

  const standingTone: Record<ReturnType<typeof standing>, BadgeTone> = { up_to_date: "success", ahead: "warning", behind: "danger" };
  const standingWords = { up_to_date: t.histories.upToDate, ahead: t.histories.ahead, behind: t.histories.behind };
</script>

{#snippet help()}
  {#each t.help as line (line)}<p class="help">{line}</p>{/each}
{/snippet}

{#snippet status()}
  {#if view.kind === "shown"}
    {@const vector = vectorOf(view.answer)}
    {#if view.answer.health.read_only}<Badge tone="warning">{t.status.readOnly}</Badge>
    {:else if vector?.missing}<Badge tone="warning">{t.status.noVector}</Badge>
    {:else}<Badge tone="success">{t.status.healthy}</Badge>{/if}
  {/if}
{/snippet}

{#snippet refusal(error: { code: string; message: string })}
  <Notice tone="danger" title={t.refusals[error.code] ?? t.refusedTitle} live>
    <p class="muted">{error.message}</p>
    {#if onretry}<Button emphasis="outline" onclick={() => onretry?.()}>{t.retry}</Button>{/if}
  </Notice>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status} helpLabel={content.how} {help}>
  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error)}
  {:else}
    {@const answer = view.answer}
    {@const vector = vectorOf(answer)}
    <div class="figures">
      <StatTile label={t.figures.size} value={t.figures.sizeText(answer.server.size_bytes)} upIs="neutral" />
      <StatTile label={t.figures.connections} value={t.figures.connectionsText(answer.connections.in_use, answer.connections.limit)} upIs="bad" />
      <StatTile label={t.figures.answered} value={t.figures.ms(answer.health.answered_ms)} upIs="bad" />
      <StatTile label={t.figures.version} value={String(answer.server.major)} upIs="neutral" />
    </div>

    <section class="part" aria-labelledby="database-vector">
      <h2 class="subtitle" id="database-vector">{t.vector.title}</h2>
      {#if vector && !vector.missing}
        <Card title={t.vector.name} headingLevel={3} description={t.vector.present(vector.version ?? "")}>
          <p class="muted">{t.vector.presentBody}</p>
        </Card>
      {:else if vector}
        {@const why = t.vector.missing[vector.missing ?? ""]}
        <Notice tone="warning" title={why?.title ?? vector.missing ?? ""}>
          <p class="muted">{why?.body}</p>
          {#if vector.message}<p class="small">{t.vector.said}: <code class="code">{vector.message}</code></p>{/if}
        </Notice>
        {#if vector.needed_by.length > 0}
          <p class="label">{t.vector.turnsOff}</p>
          <ul class="list">
            {#each vector.needed_by as feature (feature)}<li>{t.vector.features[feature] ?? feature}</li>{/each}
          </ul>
        {/if}
      {/if}
    </section>

    <section class="part" aria-labelledby="database-connections">
      <h2 class="subtitle" id="database-connections">{t.connections.title}</h2>
      <Meter
        label={t.connections.meter}
        value={answer.connections.in_use}
        max={answer.connections.limit}
        valueText={t.connections.meterText(answer.connections.in_use, answer.connections.limit)}
        tone={crowded(answer) ? "warning" : "accent"}
      />
      <p class="muted">{t.connections.here(answer.connections.here)} {t.connections.reserved(answer.connections.reserved)}</p>
      {#if crowded(answer)}<Notice tone="warning" title={t.connections.title}>{t.connections.full}</Notice>{/if}
    </section>

    <section class="part" aria-labelledby="database-server">
      <h2 class="subtitle" id="database-server">{t.server.title}</h2>
      <dl class="facts">
        <dt>{t.server.version}</dt>
        <dd>{answer.server.version}</dd>
        <dt>{t.server.place}</dt>
        <dd><code class="code">{answer.server.place}</code></dd>
        <dt>{t.server.started}</dt>
        <dd>{content.time(answer.server.started_at)}</dd>
        <dt>{t.server.readOnly}</dt>
        <dd>{answer.health.read_only ? t.server.readOnlyYes : t.server.readOnlyNo}</dd>
        <dt>{t.server.walls}</dt>
        <dd>{answer.health.tenant_rls ? t.server.wallsYes : t.server.wallsNo}</dd>
      </dl>
    </section>

    <section class="part" aria-labelledby="database-histories">
      <h2 class="subtitle" id="database-histories">{t.histories.title}</h2>
      <ul class="histories">
        {#each answer.histories as history (history.table)}
          {@const stands = standing(history)}
          <li class="history">
            <span class="label">{t.histories.kinds[history.kind] ?? history.kind}</span>
            <Badge tone={standingTone[stands]}>{standingWords[stands]}</Badge>
            <span class="muted">{t.histories.applied(history.applied, history.newest)}</span>
            {#if history.description}<span class="small muted">{t.histories.newest(history.description)}</span>{/if}
            {#if stands === "ahead" && history.newest !== null && history.known !== null}
              <span class="small">{t.histories.aheadBody(history.newest, history.known)}</span>
            {/if}
          </li>
        {/each}
      </ul>
      <Disclosure label={t.histories.technical}>
        <ul class="list">
          {#each answer.histories as history (history.table)}<li><code class="code">{history.table}</code></li>{/each}
        </ul>
      </Disclosure>
      <Disclosure label={t.extensions.title} detail={t.extensions.detail(answer.extensions.length)}>
        <Table
          caption={t.extensions.label}
          captionHidden
          columns={[
            { key: "name", label: t.extensions.columns.name },
            { key: "version", label: t.extensions.columns.version },
            { key: "schema", label: t.extensions.columns.schema },
          ]}
          rows={answer.extensions}
          rowKey={(extension: Installed) => extension.name}
          density="compact"
          narrow="cards"
        >
          {#snippet cell(extension, key)}
            {#if key === "name"}<code class="code">{extension.name}</code>
            {:else if key === "version"}{extension.version}
            {:else}<code class="code">{extension.schema}</code>{/if}
          {/snippet}
        </Table>
      </Disclosure>
    </section>
  {/if}

  <section class="part" aria-labelledby="database-vault">
    <h2 class="subtitle" id="database-vault">{t.vault.title}</h2>
    <p class="muted">{t.vault.summary}</p>
    {#if vault.kind === "loading"}
      <p class="muted" role="status">{t.loading}</p>
    {:else if vault.kind === "refused"}
      {@render refusal(vault.error)}
    {:else if vault.answer.secrets.length === 0}
      <Notice tone="info" title={t.vault.empty.title}>{t.vault.empty.body}</Notice>
    {:else}
      {@const secrets = vault.answer.secrets}
      <p class="label">{t.vault.count(secrets.length)}</p>
      <Table
        caption={t.vault.label}
        captionHidden
        columns={[
          { key: "what", label: t.vault.columns.what },
          { key: "of", label: t.vault.columns.of },
          { key: "kept", label: t.vault.columns.keptBy },
          { key: "saved", label: t.vault.columns.saved },
          { key: "hint", label: t.vault.columns.endsWith },
        ]}
        rows={secrets}
        rowKey={(secret: Sealed) => secret.name}
        narrow="cards"
      >
        {#snippet cell(secret, key)}
          {#if key === "what"}{t.vault.what[secret.what] ?? secret.what}
          {:else if key === "of"}<span class="wrap">{secret.of}</span>
          {:else if key === "kept"}{t.vault.domains[secret.domain] ?? secret.domain}
          {:else if key === "saved"}{secret.sealed_at === null ? t.vault.notRecorded : content.time(secret.sealed_at)}
          {:else if secret.hint}<code class="code">{secret.hint}</code>
          {:else}<span class="muted">{t.vault.noHint}</span>{/if}
        {/snippet}
      </Table>
      <Disclosure label={t.vault.details}>
        <Table
          caption={t.vault.details}
          captionHidden
          columns={[
            { key: "name", label: t.vault.name },
            { key: "table", label: t.vault.table },
          ]}
          rows={secrets}
          rowKey={(secret: Sealed) => secret.name}
          density="compact"
          narrow="cards"
        >
          {#snippet cell(secret, key)}
            {#if key === "name"}<code class="code">{secret.name}</code>{:else}<code class="code">{secret.table}</code>{/if}
          {/snippet}
        </Table>
      </Disclosure>
    {/if}
    <p class="small muted">{t.vault.customers} {t.vault.sessions}</p>
  </section>
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .part {
    display: grid;
    gap: var(--cl-space-s);
  }

  .subtitle {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .label {
    margin: 0;
    font: var(--cl-type-label);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    margin: 0;
    font: var(--cl-type-small);
  }

  .code {
    font: var(--cl-type-code);
    overflow-wrap: anywhere;
  }

  .wrap {
    overflow-wrap: anywhere;
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(16ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .facts {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--cl-space-xs) var(--cl-space-m);
    margin: 0;
  }

  .facts dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .list,
  .histories {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .history {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--cl-space-2xs) var(--cl-space-s);
  }
</style>
