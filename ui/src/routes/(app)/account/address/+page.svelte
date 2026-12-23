<!-- /account/address: reads the space's addresses through the generated client, and changes them (AddressView). A domain of their own shows only while the one answer has `tenancy.own_domains` on. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../api/call.ts";
  import {
    tenancyAddressGet,
    tenancyDomainAdd,
    tenancyDomainCheck,
    tenancyDomainRemove,
    tenancyDomainSet,
    tenancyUsernameTake,
    type AddressChanged,
  } from "../../../../api/generated/tenancy.ts";
  import { access, on } from "../../../access.svelte.ts";
  import AddressView, { type AddressState } from "./AddressView.svelte";
  import { content } from "./content.ts";

  let view = $state<AddressState>({ kind: "loading" });
  const answer = access();
  const ownDomains = $derived(on(answer?.answer, "tenancy.own_domains"));

  const asApiError = (error: unknown) =>
    error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0);

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "ready", address: await call(tenancyAddressGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  /** One change at a time: `busy` names it, `on` where its refusal is shown. */
  async function change(busy: string, on: string, run: () => Promise<AddressChanged>) {
    if (view.kind !== "ready" || view.busy) return;
    const address = view.address;
    view = { kind: "ready", address, busy };
    try {
      view = { kind: "ready", address: (await run()).address };
    } catch (error) {
      view = { kind: "ready", address, error: asApiError(error), on };
    }
  }

  const take = (label: string, suffix: string) =>
    change("take", "take", () => call(tenancyUsernameTake, { label, suffix }));
  const add = (domain: string, replaces?: string) =>
    change("add", "add", () => call(tenancyDomainAdd, { domain, replaces: replaces ?? null }));
  const check = (domain: string) => change(`check:${domain}`, domain, () => call(tenancyDomainCheck, { domain }));
  const set = (domain: string, connection: string, replace: boolean) =>
    change(`set:${domain}`, domain, () => call(tenancyDomainSet, { domain, connection, replace }));
  const remove = (domain: string) => change(`remove:${domain}`, domain, () => call(tenancyDomainRemove, { domain }));

  // A refusal's `next` and the plans are pages of the hub's own (its sign-in, its pricing), not
  // this app's routes: the browser goes there itself.
  function next(path: string) {
    window.location.assign(path);
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<AddressView
  {view}
  ontake={take}
  onadd={add}
  oncheck={check}
  onset={set}
  onremove={remove}
  onretry={load}
  onnext={next}
  {ownDomains}
/>
