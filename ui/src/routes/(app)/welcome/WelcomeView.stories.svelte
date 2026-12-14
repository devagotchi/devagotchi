<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import WelcomeView from "./WelcomeView.svelte";
  import { claimed, filled, free, taken } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Welcome", component: WelcomeView });
</script>

<Story name="Straight after the claim" args={{ view: { kind: "shown", profile: claimed }, check: free }} />
<Story name="A username that is taken" args={{ view: { kind: "shown", profile: claimed }, check: taken }} />
<Story name="Filled from Google" args={{ view: { kind: "shown", profile: filled }, check: free }} />
<Story name="Reading" args={{ view: { kind: "loading" } }} />
