<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import CustomersView from "./CustomersView.svelte";
  import { asStaff, console, empty, needsOperator, notFound, waiting } from "../../fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Customers",
    component: CustomersView,
  });
</script>

<Story name="Loading">
  <CustomersView view={{ kind: "loading" }} />
</Story>

<Story name="Empty">
  <CustomersView view={{ kind: "shown", console: empty }} />
</Story>

<Story name="Full">
  <CustomersView view={{ kind: "shown", console }} onadmit={() => {}} onplan={() => {}} />
</Story>

<Story name="Letting in">
  <CustomersView view={{ kind: "shown", console, busy: waiting.tenant }} />
</Story>

<Story name="As staff">
  <CustomersView view={{ kind: "shown", console: asStaff }} />
</Story>

<Story name="Change refused">
  <CustomersView view={{ kind: "shown", console: asStaff, error: needsOperator }} onretry={() => {}} />
</Story>

<Story name="Refused">
  <CustomersView view={{ kind: "refused", error: notFound }} onnext={() => {}} />
</Story>
