<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import StaffView from "./StaffView.svelte";
  import { asStaff, console, empty, notFound, staffLink } from "../../fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Staff",
    component: StaffView,
  });
</script>

<Story name="Loading" asChild>
  <StaffView view={{ kind: "loading" }} />
</Story>

<Story name="Empty" asChild>
  <StaffView view={{ kind: "shown", console: empty }} oninvite={() => {}} />
</Story>

<Story name="Full" asChild>
  <StaffView view={{ kind: "shown", console }} oninvite={() => {}} onremove={() => {}} />
</Story>

<Story name="Link made" asChild>
  <StaffView view={{ kind: "shown", console, made: staffLink }} oninvite={() => {}} onremove={() => {}} />
</Story>

<Story name="As staff" asChild>
  <StaffView view={{ kind: "shown", console: asStaff }} />
</Story>

<Story name="Refused" asChild>
  <StaffView view={{ kind: "refused", error: notFound }} onnext={() => {}} />
</Story>
