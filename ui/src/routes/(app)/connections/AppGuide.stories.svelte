<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import AppGuide from "./AppGuide.svelte";
  import { list } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Connections/App guide",
    component: AppGuide,
  });
</script>

<Story name="Full" asChild>
  <AppGuide callUrl={list.call_url} keysUrl={list.keys_url} />
</Story>
