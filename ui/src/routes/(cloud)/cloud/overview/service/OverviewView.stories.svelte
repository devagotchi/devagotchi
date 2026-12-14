<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import OverviewView from "./OverviewView.svelte";
  import { asStaff, console, empty, notFound, unmetered, usage } from "../../fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Overview",
    component: OverviewView,
  });
</script>

<Story name="Loading">
  <OverviewView view={{ kind: "loading" }} />
</Story>

<Story name="A month of use">
  <OverviewView view={{ kind: "shown", console, usage }} />
</Story>

<Story name="As staff">
  <OverviewView view={{ kind: "shown", console: asStaff, usage }} />
</Story>

<Story name="No customers yet">
  <OverviewView view={{ kind: "shown", console: empty, usage: unmetered }} />
</Story>

<Story name="Not staff">
  <OverviewView view={{ kind: "refused", error: notFound }} />
</Story>
