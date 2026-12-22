<!-- ProvidersView: Settings' Providers, the services this one runs on, a tab per kind (DNS, email, text messages, sign-in, payments, telemetry): the accounts connected (which one is in use, the hints of their secrets, what the provider said when last asked), then the catalog, its recommended provider first. Connecting draws its form from the provider's credentials, says where to get them and what the provider requires, and is checked by the provider before anything is kept. Staff see it without changing it. -->
<script lang="ts">
  import type { Kind, ProviderConnect, ProviderEntry } from "../../../../../api/generated/providers.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Tabs from "#coldlight/primitives/Tabs/Tabs.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content } from "../../content.ts";
  import type { ProvidersState } from "../../state.ts";
  import { providers as t } from "./content.ts";

  interface Props {
    view: ProvidersState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    onconnect?: (input: ProviderConnect) => void;
    oncheck?: (id: string) => void;
    onuse?: (id: string) => void;
    ondisconnect?: (id: string) => void;
    onretry?: () => void;
  }

  let { view, nav, onconnect, oncheck, onuse, ondisconnect, onretry }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view.answer : undefined);
  const busy = $derived(view.kind === "shown" && view.busy === true);
  const canChange = $derived(shown?.may_change ?? false);

  let selected = $state<string>("dns");
  const tabs = $derived(
    (shown?.catalog.kinds ?? []).map((catalog) => ({
      id: catalog.kind,
      label: catalog.label + t.count(shown?.accounts.filter((account) => account.kind === catalog.kind).length ?? 0),
    })),
  );

  /** The provider whose connect form is open, and what has been typed in it. */
  let open = $state<{ kind: Kind; id: string } | null>(null);
  let typed = $state<Record<string, string>>({});
  let label = $state("");

  function start(provider: ProviderEntry) {
    open = { kind: provider.kind, id: provider.id };
    typed = Object.fromEntries(provider.credentials.map((credential) => [credential.id, ""]));
    label = "";
  }

  function submit(event: SubmitEvent, provider: ProviderEntry) {
    event.preventDefault();
    const credentials = Object.fromEntries(Object.entries(typed).filter(([, value]) => value.trim() !== ""));
    onconnect?.({ kind: provider.kind, provider: provider.id, label: label.trim() || null, credentials });
  }

  // A connection kept closes its form; one refused keeps it open with what was typed.
  $effect(() => {
    if (view.kind === "shown" && view.recorded && !view.error) open = null;
  });
</script>

{#snippet status()}
  {#if shown}<Badge tone={shown.accounts.length > 0 ? "success" : "neutral"}>{t.connectedCount(shown.accounts.length)}</Badge>{/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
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
      <Notice tone="danger" title={t.refusals[view.error.code]?.title ?? content.changeRefused} live>{view.error.message}</Notice>
    {:else if view.kind === "shown" && view.recorded}
      <Notice tone={view.check && !view.check.ok ? "warning" : "success"} title={view.recorded} live>{view.check?.message ?? ""}</Notice>
    {/if}
    {#if !canChange}
      <Notice tone="info" title={content.staffOnly.title}>{content.staffOnly.needs("providers:manage")}</Notice>
    {/if}

    <Tabs label={t.kinds} {tabs} bind:selected>
      {#snippet panel(kind)}
        {@const catalog = shown.catalog.kinds.find((each) => each.kind === kind)}
        {@const accounts = shown.accounts.filter((account) => account.kind === kind)}
        <section class="kind" aria-label={catalog?.label}>
          <h2 class="label">{t.connected}</h2>
          {#if accounts.length === 0}
            <p class="muted">{t.none}</p>
          {:else}
            <div class="list">
              {#each accounts as account (account.id)}
                <Card title={account.label} description={account.provider_name} emphasis={account.in_use ? "raised" : "flat"}>
                  {#snippet actions()}
                    {#if account.in_use}<Badge tone="success">{t.inUse}</Badge>{/if}
                    {#if canChange}
                      {#if !account.in_use}<Button disabled={busy} onclick={() => onuse?.(account.id)}>{t.useThis}</Button>{/if}
                      <Button emphasis="quiet" disabled={busy} onclick={() => oncheck?.(account.id)}>{t.checkAgain}</Button>
                      <Button tone="danger" emphasis="quiet" disabled={busy} onclick={() => ondisconnect?.(account.id)}>{t.disconnect}</Button>
                    {/if}
                  {/snippet}
                  <dl class="facts">
                    {#each Object.entries(account.settings) as [name, value] (name)}
                      <dt>{name}</dt><dd>{value}</dd>
                    {/each}
                    {#each account.secrets as secret (secret.credential)}
                      <dt>{secret.credential}</dt><dd><code>{secret.hint}</code></dd>
                    {/each}
                    {#if account.check}
                      <dt>{t.lastCheck}</dt>
                      <dd data-ok={account.check.ok}>{account.check.message} <span class="muted">{content.time(account.check.at)}</span></dd>
                    {/if}
                  </dl>
                </Card>
              {/each}
            </div>
          {/if}

          <h2 class="label">{t.catalog}</h2>
          <div class="list">
            {#each catalog?.providers ?? [] as provider (provider.id)}
              <Card title={provider.name} description={provider.summary}>
                {#snippet actions()}
                  {#if provider.recommended}<Badge tone="accent">{t.recommended}</Badge>{/if}
                  {#if canChange && !(open?.kind === provider.kind && open.id === provider.id)}
                    <Button disabled={busy} onclick={() => start(provider)}>{t.connect}</Button>
                  {/if}
                {/snippet}
                {#if provider.requirements || provider.pricing}
                  <Disclosure label={t.details}>
                    {#if provider.requirements}<p class="small"><strong>{t.requirements}:</strong> {provider.requirements}</p>{/if}
                    {#if provider.pricing}<p class="small"><strong>{t.pricing}:</strong> {provider.pricing}</p>{/if}
                  </Disclosure>
                {/if}
                {#if open?.kind === provider.kind && open.id === provider.id}
                  <form class="connect" onsubmit={(event) => submit(event, provider)} data-provider={provider.id}>
                    <div class="where">
                      <h3 class="label">{t.where}</h3>
                      <ol>
                        {#each provider.get_credentials.steps as step, index (index)}<li>{step}</li>{/each}
                      </ol>
                      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the provider's own page, from the catalog -->
                      <a href={provider.get_credentials.url} target="_blank" rel="noopener noreferrer">{t.open} {provider.name}</a>
                    </div>
                    {#each provider.credentials as credential (credential.id)}
                      <Field
                        label={credential.optional ? `${credential.label} (${t.optional})` : credential.label}
                        type={credential.secret ? "password" : "text"}
                        autocomplete={credential.secret ? "off" : undefined}
                        hint={[credential.hint, credential.secret ? t.secretHint : null].filter(Boolean).join(" ")}
                        required={!credential.optional}
                        bind:value={typed[credential.id]}
                      />
                    {/each}
                    <Field label={t.label} hint={t.labelHint} bind:value={label} />
                    <p class="small muted">{t.checked(provider.checked_on)}{#if provider.gaps}&nbsp;{t.gaps}: {provider.gaps}{/if}</p>
                    <div class="actions">
                      <Button type="submit" tone="accent" emphasis="solid" busy={busy}>{busy ? t.connecting : t.connect}</Button>
                      <Button emphasis="quiet" disabled={busy} onclick={() => (open = null)}>{t.cancel}</Button>
                    </div>
                  </form>
                {/if}
              </Card>
            {/each}
          </div>
        </section>
      {/snippet}
    </Tabs>
  {/if}
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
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

  .kind,
  .list,
  .connect {
    display: grid;
    gap: var(--cl-space-m);
  }

  .facts {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--cl-space-xs) var(--cl-space-m);
    margin: 0;
  }

  .facts dd {
    margin: 0;
  }

  .facts dd[data-ok="false"] {
    color: var(--cl-color-danger-fg);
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
</style>
