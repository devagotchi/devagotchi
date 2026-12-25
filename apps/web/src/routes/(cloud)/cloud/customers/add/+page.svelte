<!-- /cloud/customers/add: reads what the form offers through the generated client (tenancy_customer_form), asks the engine about the friendly address for their space as staff type (a moment after the last key, tenancy_invite_address) and adds the customer (tenancy_customer_make): their account and space made at once, their welcome emailed or its link shown this once to hand over (AddView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { tenancyCustomerForm, tenancyCustomerMake, tenancyInviteAddress, type InviteAddress, type InviteAddressIn } from "../../../../../api/generated/tenancy.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import AddView from "./AddView.svelte";
  import { content } from "./content.ts";
  import { makeOf, type AddressOffer, type AddState, type CustomerChoice } from "./state.ts";

  let view = $state<AddState>({ kind: "loading" });
  let address = $state<InviteAddress | undefined>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let asking = 0;
  const nav = pageNav();

  /** The address as staff type it, asked a moment after the last change; only the latest answer counts. */
  function askAddress(asked: InviteAddressIn) {
    clearTimeout(timer);
    timer = setTimeout(() => {
      const mine = ++asking;
      call(tenancyInviteAddress, asked)
        .then((answer) => {
          if (mine === asking) address = answer;
        })
        .catch(() => {
          if (mine === asking) address = undefined;
        });
    }, 300);
  }

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    address = undefined;
    try {
      view = { kind: "shown", form: await call(tenancyCustomerForm, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function add(choice: CustomerChoice, offered: AddressOffer) {
    if (view.kind !== "shown" || view.busy) return;
    const form = view.form;
    view = { kind: "shown", form, busy: true };
    try {
      view = { kind: "shown", form, made: await call(tenancyCustomerMake, makeOf(choice, offered)) };
    } catch (error) {
      view = { kind: "shown", form, error: asApiError(error) };
    }
  }

  onMount(() => {
    void load();
    return () => clearTimeout(timer);
  });
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<AddView {view} {address} nav={nav()} onadd={add} onaddress={askAddress} onagain={load} onretry={load} />
