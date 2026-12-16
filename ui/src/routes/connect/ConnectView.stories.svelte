<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import ConnectView from "./ConnectView.svelte";
  import { answer, refused } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Connect",
    component: ConnectView,
  });
</script>

<Story name="Ready" asChild>
  <ConnectView view={{ kind: "ready", answer }} />
</Story>

<Story name="Loading" asChild>
  <ConnectView view={{ kind: "loading" }} />
</Story>

<Story name="Failed" asChild>
  <ConnectView view={{ kind: "failed", error: refused }} onretry={() => {}} />
</Story>
