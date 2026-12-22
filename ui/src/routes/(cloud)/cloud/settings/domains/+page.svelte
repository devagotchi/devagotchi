<!-- /cloud/settings/domains: reads the service's names through the generated client (DomainsView), adds a name with its part, checks one now and takes one off, each answered with what it recorded and the list as it is after. A refused change keeps the list it came with. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { hostsAdd, hostsCheck, hostsList, hostsRemove, type HostAdd, type HostsChanged } from "../../../../../api/generated/hosts.ts";
  import { content } from "../../content.ts";
  import { domains as t } from "./content.ts";
  import DomainsView from "./DomainsView.svelte";
  import type { DomainsScreenState } from "./state.ts";
  import { pageNav } from "../../../../page-nav.ts";

  let view = $state<DomainsScreenState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(hostsList, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  /** Sends one change and shows its answer: what it recorded, over the list as it is now. */
  async function change(action: "add" | "check" | "remove", name: string, send: () => Promise<HostsChanged>) {
    if (view.kind !== "shown" || view.busy) return;
    const { answer } = view;
    view = { kind: "shown", answer, busy: { action, name } };
    try {
      const changed = await send();
      view = { kind: "shown", answer: changed.hosts, recorded: changed.recorded };
    } catch (error) {
      view = { kind: "shown", answer, error: asApiError(error) };
    }
  }

  const add = (input: HostAdd) => change("add", input.name, () => call(hostsAdd, input));
  const check = (name: string) => change("check", name, () => call(hostsCheck, { name }));
  const remove = (name: string) => change("remove", name, () => call(hostsRemove, { name }));

  onMount(() => {
    void load();
  });
</script>

<svelte:head>
  <title>{t.title} · {content.title}</title>
</svelte:head>

<DomainsView
  {view}
  nav={nav()}
  onadd={(input) => void add(input)}
  oncheck={(name) => void check(name)}
  onremove={(name) => void remove(name)}
  onretry={() => void load()}
/>
