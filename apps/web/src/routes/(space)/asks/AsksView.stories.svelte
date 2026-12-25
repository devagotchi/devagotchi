<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import AsksView from "./AsksView.svelte";
  import { asks, none } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Asks", component: AsksView });
</script>

<Story name="Three things wait" args={{ view: { kind: "shown", answer: asks } }} />
<Story name="Not told on a phone yet" args={{ view: { kind: "shown", answer: asks, push: { available: true, public_key: "k", phones: 0 } } }} />
<Story name="Nothing waits" args={{ view: { kind: "shown", answer: { asks: [], unread: [] } } }} />
<Story name="Part could not be read" args={{ view: { kind: "shown", answer: none } }} />
<Story name="Reading" args={{ view: { kind: "loading" } }} />
