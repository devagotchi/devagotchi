<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import JoinView from "./JoinView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Join", component: JoinView, parameters: { layout: "fullscreen" } });
</script>

<Story name="Loading" args={{ view: { kind: "loading" } }} />
<Story name="Ready" args={{ view: { kind: "ready", check: fixtures.check } }} />
<Story name="Ready on a plain plan" args={{ view: { kind: "ready", check: fixtures.plain } }} />
<Story name="Ready with no first name" args={{ view: { kind: "ready", check: { ...fixtures.plain, first_name: "" } } }} />
<Story name="Saving" args={{ view: { kind: "ready", check: fixtures.check }, saving: true }} />
<Story name="A weak password" args={{ view: { kind: "ready", check: fixtures.check }, error: fixtures.weak }} />
<Story name="Refused while saving" args={{ view: { kind: "ready", check: fixtures.check }, error: fixtures.store }} />
<Story name="A used or expired link" args={{ view: { kind: "spent" } }} />
<Story name="Refused" args={{ view: { kind: "refused", error: fixtures.store } }} />
<Story name="Done" args={{ view: { kind: "done", next: "/welcome" } }} />
