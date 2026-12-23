<!-- WaitingView: Sign-ups' waiting list. Who asked to come in and waits, the earliest first, with where they came from and the plan they will have; an operator lets each in and sets who gets in (everyone at once, or only those let in); staff only see. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { CustomerRow } from "../../../../../api/generated/tenancy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content } from "../../content.ts";
  import { isPage, type ConsoleState } from "../../state.ts";

  interface Props {
    view: ConsoleState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Lets a waiting person in, on the plan they were given. */
    onadmit?: (tenant: string) => void;
    /** Sets who gets in: `open`, `early_access`, `closed` or `none`. */
    onsignup?: (mode: string) => void;
    /** Reads the console again. */
    onretry?: () => void;
    /** Goes to a page a refusal named as its `next`. */
    onnext?: (path: string) => void;
    /** Whether the person may open Settings › Flags, where the rule shows as the flag it is. */
    flags?: boolean;
  }

  let { view, nav, onadmit, onsignup, onretry, onnext, flags = false }: Props = $props();

  const t = content.signups;
  const shown = $derived(view.kind === "shown" ? view.console : undefined);
  const waiting = $derived(shown?.customers.filter((row) => row.waiting) ?? []);
  const columns = [
    { key: "who", label: t.columns.who },
    { key: "joined", label: t.columns.joined },
    { key: "plan", label: t.columns.plan },
    { key: "actions", label: t.columns.actions, labelHidden: true },
  ];
  const planName = (id: string | null) =>
    shown?.plans.find((plan) => plan.id === id)?.name ?? shown?.plans.find((plan) => plan.default)?.name ?? content.customers.defaultPlan;
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? title} live>
    {error.message}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== content.paths.signups}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>{content.refusals[error.code]?.action ?? content.goNext}</Button>
      {:else if onretry}
        <Button onclick={onretry}>{content.refusals[error.code]?.action ?? content.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet cell(row: CustomerRow, key: string)}
  {#if key === "who"}
    <!-- Who they are, to staff who may read customers (the engine leaves it out for anyone else). -->
    <span class="who">
      {#if row.name}<span class="name">{row.name}</span>{/if}
      {#if row.username || row.email}<span class="contact">{[row.username ? content.person.username(row.username) : "", row.email ?? ""].filter(Boolean).join(" · ")}</span>{/if}
      {#if row.hosts[0]}<span>{row.hosts[0]}</span>{/if}
      <code class="id">{row.tenant}</code>
    </span>
  {:else if key === "joined"}
    {row.made_by ?? t.direct}
  {:else if key === "plan"}
    {planName(row.plan)}
  {:else if key === "actions" && shown?.can_change}
    {@const busy = view.kind === "shown" && view.busy === row.tenant}
    <Button tone="accent" emphasis="solid" aria-label={busy ? content.customers.lettingLabel(row.tenant) : content.customers.letInLabel(row.tenant)} {busy} onclick={() => onadmit?.(row.tenant)}>
      {busy ? content.customers.letting : content.customers.letIn}
    </Button>
  {/if}
{/snippet}

{#snippet status()}
  {#if shown}
    <Badge tone={waiting.length > 0 ? "pending" : "neutral"}>{waiting.length > 0 ? t.waiting(waiting.length) : t.none}</Badge>
    <Badge tone="accent">{content.signUp[shown.sign_up] ?? shown.sign_up}</Badge>
  {/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status} helpLabel={content.how} {help}>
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
    <section class="rule" aria-labelledby="rule-title" id="sign-up">
      <div class="rule-words">
        <h2 class="rule-title" id="rule-title">{t.rule}</h2>
        <p class="note">{content.signUpMeans[view.console.sign_up] ?? ""}</p>
        {#if flags}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own page, from its meta.ts -->
          <p class="note"><a class="way" href={content.paths.signUpFlag}>{t.asFlag}</a></p>
        {/if}
      </div>
      {#if view.console.can_change}
        <div class="choice" role="group" aria-labelledby="rule-title">
          {#each content.signUpRules as mode (mode)}
            <Button
              tone={view.console.sign_up === mode ? "accent" : "neutral"}
              emphasis={view.console.sign_up === mode ? "solid" : "outline"}
              aria-pressed={view.console.sign_up === mode}
              busy={view.busy === "sign-up"}
              disabled={view.console.sign_up === mode}
              onclick={() => onsignup?.(mode)}>{content.signUpChoice[mode]}</Button
            >
          {/each}
        </div>
      {/if}
    </section>
    <Table caption={t.caption} {columns} rows={waiting} rowKey={(row) => row.tenant} {cell}>
      {#snippet empty()}
        <Notice tone="info" title={t.empty.title}>{t.empty.body}</Notice>
      {/snippet}
    </Table>
  {/if}
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  /* The way to the rule among the flags, in the accent's own text colour. */
  .way {
    color: var(--cl-color-accent-fg);
    font-weight: var(--cl-weight-medium);
  }

  .rule {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
    align-items: center;
    justify-content: space-between;
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
  }

  .rule-words {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .rule-title {
    margin: 0;
    font: var(--cl-type-label);
  }

  .choice {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .who {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .name {
    font: var(--cl-type-label);
  }

  .contact {
    overflow-wrap: anywhere;
  }

  .id {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }
</style>
