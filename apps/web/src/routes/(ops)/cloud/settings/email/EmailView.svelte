<!-- EmailView: Cloud Admin › Settings › Email. At the top, how mail goes now (the provider, how it is reached, the address it is sent as, the secrets as hints only) with a test sent to an address typed there; then the choice of how mail goes: a provider (a mailbox over SMTP, a sending service's API, or any server), its own steps and links to make the key, its fields (a secret typed into a password field, never shown again), the address to send as, proven by the provider before anything is kept; then whether it arrives: each record the domain needs for that provider, as DNS answers it, and "Set them for me" through the DNS provider for those the hub can set, after a confirmation listing each; then the last sends and failures, each recipient masked. Staff with service:read see all of it and change none. Draws only: the page reads and writes. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { ApiError } from "../../../../../api/call.ts";
  import type { MailRecord, MailSave, MailSendRow, ProviderEntry, RecordState } from "../../../../../api/generated/notify.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import type { BadgeTone } from "#coldlight/primitives/Badge/Badge.variants.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content } from "../../content.ts";
  import { isPage } from "../../state.ts";
  import { email as t } from "./content.ts";
  import { LINKS, groupsOf, keepsSecrets, labelOf, required, saveOf, settable, startOf, type EmailState, type RecordsState } from "./state.ts";

  interface Props {
    view: EmailState;
    records: RecordsState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    onsave?: (input: MailSave) => void;
    ontest?: (to: string) => void;
    /** Sets these records (by key) through the DNS provider in use. */
    onset?: (keys: string[]) => void;
    oncheck?: () => void;
    onretry?: () => void;
    /** The provider whose form is open, by id; bindable, so a story can open one. */
    choosing?: string;
  }

  let { view, records, nav, onsave, ontest, onset, oncheck, onretry, choosing = $bindable("") }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view.answer : undefined);
  const busy = $derived(view.kind === "shown" ? view.busy : undefined);
  const canChange = $derived(shown?.can_change ?? false);
  const chosen = $derived(shown?.providers.find((provider) => provider.id === choosing));

  /** A provider's form as it starts: each field empty, or its default. */
  const startFor = (id: string) => {
    const provider = view.kind === "shown" ? view.answer.providers.find((each) => each.id === id) : undefined;
    return provider ? startOf(provider) : {};
  };
  let typed = $state<Record<string, string>>(untrack(() => startFor(choosing)));
  let from = $state(untrack(() => (view.kind === "shown" ? view.answer.from : "")));
  let testTo = $state("");
  let confirming = $state(false);

  /** A provider chosen: its form starts from its own defaults, before it is drawn. */
  function choose(id: string) {
    typed = startFor(id);
    choosing = id;
    if (shown && !from) from = shown.from;
  }

  function save(event: SubmitEvent, provider: ProviderEntry) {
    event.preventDefault();
    onsave?.(saveOf(provider, typed, from));
  }

  function test(event: SubmitEvent) {
    event.preventDefault();
    ontest?.(testTo.trim());
  }

  // A save that was proven closes its form; one refused keeps it open with what was typed.
  $effect(() => {
    if (view.kind === "shown" && view.saved && !view.error) choosing = "";
  });

  const options = $derived([
    { value: "", label: t.choose.pick },
    ...groupsOf(shown?.providers ?? []).flatMap(({ group, providers }) =>
      providers.map((provider) => ({ value: provider.id, label: `${t.choose.groups[group]}: ${provider.name}` })),
    ),
  ]);

  const recordTones: Record<RecordState, BadgeTone> = {
    right: "success",
    missing: "warning",
    wrong: "danger",
    present: "neutral",
    at_vendor: "pending",
    unread: "neutral",
  };
  const shownRecords = $derived(records.kind === "shown" ? records.answer : undefined);
  const toSet = $derived(shownRecords ? settable(shownRecords) : []);
  const recordsBusy = $derived(records.kind === "shown" && records.busy === true);

  function setAll() {
    confirming = false;
    onset?.(toSet.map((record) => record.key));
  }

  const outcome = (send: MailSendRow) => (send.ok ? t.sends.ok : t.sends.failures[send.failure ?? "rejected"]);
</script>

{#snippet refusal(error: ApiError)}
  <Notice tone="danger" title={t.refusals[error.code]?.title ?? content.changeRefused} live>
    {error.message}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== t.paths.here}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a page the hub names in its refusal (Providers, its sign-in), loaded in full -->
        <a class="link" href={error.next} data-sveltekit-reload>{content.goNext}</a>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet status()}
  {#if shown}
    <Badge tone={shown.in_use ? "success" : "warning"}>{!shown.in_use ? t.status.none : shown.in_use.source === "install" ? t.status.install : t.status.sending(shown.in_use.provider_name)}</Badge>
  {/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

{#snippet links(provider: ProviderEntry)}
  <ul class="links">
    {#each LINKS as id (id)}
      {@const link = provider.links[id]}
      {#if link}
        <li>
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the provider's own page, from the catalog -->
          <a class="link" href={link.url} target="_blank" rel="noopener noreferrer" aria-label={`${link.label} (${t.choose.opens})`}>{link.label}</a>
        </li>
      {/if}
    {/each}
  </ul>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status} helpLabel={content.how} {help}>
  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code]?.title ?? content.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        <Button onclick={onretry}>{content.retry}</Button>
      {/snippet}
    </Notice>
  {:else if shown}
    {#if view.kind === "shown" && view.error}
      {@render refusal(view.error)}
    {:else if view.kind === "shown" && view.saved}
      <Notice tone="success" title={t.choose.saved} live>{view.saved}</Notice>
    {/if}
    {#if !canChange}
      <Notice tone="info" title={content.staffOnly.title}>{content.staffOnly.needs("settings:manage")}</Notice>
    {/if}

    <section class="part" aria-labelledby="email-now">
      <h2 class="subtitle" id="email-now">{t.now.title}</h2>
      {#if !shown.in_use}
        <p class="muted">{t.now.none}</p>
      {:else}
        <Card title={shown.in_use.provider_name} description={shown.in_use.source === "install" || shown.in_use.label === shown.in_use.provider_name ? undefined : shown.in_use.label} emphasis="raised">
          {#snippet actions()}
            <Badge tone={shown.in_use?.source === "provider" ? "accent" : "neutral"}>{t.now.source[shown.in_use!.source]}</Badge>
          {/snippet}
          <dl class="facts">
            <dt>{t.now.how}</dt>
            <dd>{shown.in_use.summary}</dd>
            <dt>{t.now.from}</dt>
            <dd>{shown.from || t.now.noFrom}</dd>
            {#each Object.entries(shown.in_use.settings) as [name, value] (name)}
              <dt>{labelOf(shown, name)}</dt><dd><code class="code">{value}</code></dd>
            {/each}
            {#each shown.in_use.secrets as secret (secret.credential)}
              <dt>{labelOf(shown, secret.credential)}</dt><dd><code class="code">{secret.hint}</code> <span class="small muted">{t.now.kept}</span></dd>
            {/each}
          </dl>
          {#if shown.in_use.source === "install"}<p class="small muted">{t.now.installHelp}</p>{/if}
        </Card>
        {#if canChange}
          <form class="test" onsubmit={test} aria-labelledby="email-test">
            <h3 class="label" id="email-test">{t.test.title}</h3>
            <Field label={t.test.to} type="email" autocomplete="email" hint={t.test.toHint} required bind:value={testTo} />
            <div class="actions">
              <Button type="submit" busy={busy === "test"} disabled={busy !== undefined}>{busy === "test" ? t.test.sending : t.test.send}</Button>
            </div>
          </form>
          {#if view.kind === "shown" && view.tested}
            <Notice tone={view.tested.ok ? "success" : "danger"} title={view.tested.ok ? t.test.sent : t.test.refused} live>{view.tested.message}</Notice>
          {/if}
        {/if}
      {/if}
    </section>

    {#if canChange}
      <section class="part" aria-labelledby="email-choose">
        <h2 class="subtitle" id="email-choose">{shown.in_use ? t.choose.change : t.choose.title}</h2>
        <Select label={t.choose.provider} hint={t.choose.providerHint} {options} value={choosing} onchange={(event) => choose(event.currentTarget.value)} />
        {#if chosen}
          <form class="connect" onsubmit={(event) => save(event, chosen)} data-provider={chosen.id}>
            <Card title={chosen.name} description={chosen.summary}>
              {#snippet actions()}
                {#if chosen.recommended}<Badge tone="accent">{t.choose.recommended}</Badge>{/if}
              {/snippet}
              {@render links(chosen)}
              <div class="where">
                <h3 class="label">{t.choose.where}</h3>
                <ol>
                  {#each chosen.get_credentials.steps as step, index (index)}<li>{step}</li>{/each}
                </ol>
              </div>
              {#if chosen.requirements || chosen.pricing}
                <Disclosure label={t.choose.details}>
                  {#if chosen.requirements}<p class="small"><strong>{t.choose.requirements}:</strong> {chosen.requirements}</p>{/if}
                  {#if chosen.pricing}<p class="small"><strong>{t.choose.pricing}:</strong> {chosen.pricing}</p>{/if}
                </Disclosure>
              {/if}
            </Card>
            {#each chosen.credentials as credential (credential.id)}
              {#if (credential.choices ?? []).length > 0}
                <Select
                  label={credential.label}
                  hint={credential.hint ?? undefined}
                  options={(credential.choices ?? []).map((choice) => ({ value: choice, label: t.choose.choices[choice] ?? choice }))}
                  bind:value={typed[credential.id]}
                />
              {:else}
                <Field
                  label={credential.optional ? `${credential.label} (${t.choose.optional})` : credential.label}
                  type={credential.secret ? "password" : "text"}
                  autocomplete={credential.secret ? "off" : undefined}
                  hint={[credential.hint, credential.secret ? (keepsSecrets(shown, chosen) ? t.choose.keep : t.choose.secret) : null].filter(Boolean).join(" ")}
                  required={required(shown, chosen, credential.id)}
                  bind:value={typed[credential.id]}
                />
              {/if}
            {/each}
            <Field label={t.choose.from} hint={t.choose.fromHint} required bind:value={from} />
            <p class="small muted">{t.choose.read(chosen.checked_on)}{#if chosen.gaps}&nbsp;{t.choose.gaps}: {chosen.gaps}{/if}</p>
            <div class="actions">
              <Button type="submit" tone="accent" emphasis="solid" busy={busy === "save"} disabled={busy !== undefined}>{busy === "save" ? t.choose.saving : t.choose.save}</Button>
              <Button emphasis="quiet" disabled={busy !== undefined} onclick={() => (choosing = "")}>{t.choose.cancel}</Button>
            </div>
          </form>
        {/if}
      </section>
    {/if}

    <section class="part" aria-labelledby="email-records">
      <h2 class="subtitle" id="email-records">{t.records.title}</h2>
      {#if records.kind === "loading"}
        <p class="muted" role="status">{t.records.loading}</p>
      {:else if records.kind === "refused"}
        {@render refusal(records.error)}
      {:else if shownRecords}
        {#if records.kind === "shown" && records.error}{@render refusal(records.error)}{/if}
        {#if records.kind === "shown" && records.changed}
          <Notice tone="success" title={t.records.changed(records.changed.length)} live>
            {t.records.changedHelp}
            <ul class="changes">{#each records.changed as change, index (index)}<li>{change}</li>{/each}</ul>
          </Notice>
        {/if}
        <Notice tone={shownRecords.records.some((record) => record.state === "missing" || record.state === "wrong") ? "warning" : "info"} title={shownRecords.domain ?? t.records.noDomain}>
          {shownRecords.message}
          {#snippet next()}
            {#if toSet.length > 0}
              <Button tone="accent" emphasis="solid" busy={recordsBusy} disabled={recordsBusy} onclick={() => (confirming = true)}>{recordsBusy ? t.records.setting : t.records.set(toSet.length)}</Button>
            {/if}
            {#if !shownRecords.dns_provider}
              <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's Providers screen, where a DNS provider is connected -->
              <a class="link" href={t.paths.providers}>{t.records.connectDns}</a>
            {/if}
            <Button disabled={recordsBusy} onclick={oncheck}>{t.records.check}</Button>
          {/snippet}
        </Notice>
        <dl class="facts">
          <dt>{t.records.dnsProvider}</dt>
          <dd>{shownRecords.dns_provider ?? t.records.noDns}</dd>
        </dl>
        {#if shownRecords.records.length > 0}
          <Table
            caption={t.records.label}
            captionHidden
            columns={[
              { key: "what", label: t.records.columns.what },
              { key: "record", label: t.records.columns.record },
              { key: "state", label: t.records.columns.state },
              { key: "want", label: t.records.columns.want },
            ]}
            rows={shownRecords.records}
            rowKey={(record: MailRecord) => record.key}
            narrow="cards"
          >
            {#snippet cell(record, key)}
              {#if key === "what"}{t.records.purposes[record.purpose]}
              {:else if key === "record"}<Badge>{record.type}</Badge> <code class="code">{record.name}</code>
              {:else if key === "state"}
                <Badge tone={recordTones[record.state]}>{t.records.states[record.state]}</Badge>
                {#if record.found.length > 0}<span class="small muted">{t.records.found}: {record.found.join(" · ")}</span>{/if}
              {:else}
                {#if record.want}<Code code={record.want} display="inline" />{:else}<span class="muted">{t.records.fromVendor}</span>{/if}
                {#if record.note}<span class="small muted note">{record.note}</span>{/if}
              {/if}
            {/snippet}
          </Table>
        {/if}
        {#if !canChange && toSet.length === 0 && shownRecords.dns_provider}<p class="small muted">{t.records.staff}</p>{/if}
      {/if}
    </section>

    <section class="part" aria-labelledby="email-sends">
      <h2 class="subtitle" id="email-sends">{t.sends.title}</h2>
      <p class="small muted">{t.sends.today(shown.sent_today, shown.failed_today)}</p>
      {#if shown.sends.length === 0}
        <p class="muted">{t.sends.empty}</p>
      {:else}
        <Table
          caption={t.sends.label}
          captionHidden
          columns={[
            { key: "at", label: t.sends.columns.at },
            { key: "purpose", label: t.sends.columns.purpose },
            { key: "provider", label: t.sends.columns.provider },
            { key: "to", label: t.sends.columns.to },
            { key: "outcome", label: t.sends.columns.outcome },
          ]}
          rows={shown.sends}
          rowKey={(send: MailSendRow) => `${send.at}-${send.purpose}-${send.to}`}
          density="compact"
          narrow="cards"
        >
          {#snippet cell(send, key)}
            {#if key === "at"}{content.time(send.at)}
            {:else if key === "purpose"}{t.sends.purposes[send.purpose]}
            {:else if key === "provider"}{send.provider}
            {:else if key === "to"}<code class="code">{send.to}</code>
            {:else}
              <Badge tone={send.ok ? "success" : "danger"}>{outcome(send)}</Badge>
              {#if send.message}<span class="small muted note">{send.message}</span>{/if}
            {/if}
          {/snippet}
        </Table>
      {/if}
    </section>
  {/if}
</PageShell>

{#if shownRecords}
  <Dialog
    bind:open={confirming}
    title={t.records.confirm.title(toSet.length)}
    description={t.records.confirm.description(shownRecords.dns_provider ?? "", shownRecords.domain ?? "")}
    closeLabel={t.records.confirm.close}
  >
    <ul class="changes">
      {#each toSet as record (record.key)}
        <li><Badge>{record.type}</Badge> <code class="code">{record.name}</code> <Code code={record.want ?? ""} display="inline" /></li>
      {/each}
    </ul>
    {#snippet actions()}
      <Button emphasis="quiet" onclick={() => (confirming = false)}>{t.records.confirm.cancel}</Button>
      <Button tone="accent" emphasis="solid" onclick={setAll}>{t.records.confirm.go(toSet.length)}</Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .part,
  .connect,
  .test {
    display: grid;
    gap: var(--cl-space-m);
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

  .note {
    display: block;
  }

  .code {
    font: var(--cl-type-code);
    overflow-wrap: anywhere;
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

  .links,
  .changes {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .where {
    display: grid;
    gap: var(--cl-space-xs);
    margin-block-start: var(--cl-space-m);
  }

  .where ol {
    margin: 0;
    padding-inline-start: var(--cl-space-l);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
  }

  .link {
    color: var(--cl-color-accent-fg);
  }
</style>
