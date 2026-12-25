<!-- /cloud/settings/providers: reads the catalog and the accounts connected through the generated client (ProvidersView), and sends each change: connect (checked by the provider first), check again, use, disconnect. Each answers with the accounts as they now stand. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import {
    providersCheck,
    providersConnect,
    providersDisconnect,
    providersList,
    providersUse,
    type ProviderConnect,
    type ProvidersChanged,
  } from "../../../../../api/generated/providers.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "../../content.ts";
  import type { ProvidersState } from "../../state.ts";
  import { providers as t } from "./content.ts";
  import ProvidersView from "./ProvidersView.svelte";

  let view = $state<ProvidersState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(providersList, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  /** Run one change, then show the accounts it answered with. */
  async function change(run: () => Promise<ProvidersChanged>) {
    if (view.kind !== "shown" || view.busy) return;
    const answer = view.answer;
    view = { kind: "shown", answer, busy: true };
    try {
      const changed = await run();
      view = { kind: "shown", answer: { ...answer, accounts: changed.accounts }, recorded: changed.recorded, check: changed.check };
    } catch (error) {
      view = { kind: "shown", answer, error: asApiError(error) };
    }
  }

  const connect = (input: ProviderConnect) => change(() => call(providersConnect, input));
  const check = (id: string) => change(() => call(providersCheck, { id }));
  const use = (id: string) => change(() => call(providersUse, { id }));
  const disconnect = (id: string) => change(() => call(providersDisconnect, { id }));

  onMount(load);
</script>

<svelte:head>
  <title>{t.title} · {content.title}</title>
</svelte:head>

<ProvidersView {view} nav={nav()} onconnect={connect} oncheck={check} onuse={use} ondisconnect={disconnect} onretry={load} />
