<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import DevStatsDrawer from "./DevStatsDrawer.svelte";
  import { on, tokens } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Calls/Dev stats drawer",
    component: DevStatsDrawer,
  });
</script>

<Story name="With calls" asChild>
  <DevStatsDrawer stats={on} calls={tokens.recent} />
</Story>

<Story name="No calls" asChild>
  <DevStatsDrawer stats={on} calls={[]} />
</Story>
