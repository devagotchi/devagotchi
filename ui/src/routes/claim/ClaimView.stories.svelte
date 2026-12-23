<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import ClaimView from "./ClaimView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Claim",
    component: ClaimView,
    parameters: { layout: "fullscreen" },
  });
</script>

<Story name="Loading" args={{ view: { kind: "loading" } }} />

<Story name="Refused" args={{ view: { kind: "refused", error: fixtures.store } }} />

<Story name="Step one with the code from the link" args={{ view: { kind: "open", answer: fixtures.open, code: fixtures.code } }} />

<Story name="Step one without a code" args={{ view: { kind: "open", answer: fixtures.open, code: "" } }} />

<Story
  name="Step one with a wrong code"
  args={{ view: { kind: "open", answer: fixtures.open, code: "0000-0000-0000-0000-0000-0000" }, error: fixtures.wrongCode }}
/>

<Story name="Step one saving" args={{ view: { kind: "open", answer: fixtures.open, code: fixtures.code }, saving: true }} />

<Story name="Step two" args={{ view: { kind: "master", answer: fixtures.master } }} />

<Story name="Step two too young" args={{ view: { kind: "master", answer: fixtures.master }, error: fixtures.tooYoung }} />

<Story name="Step two username taken" args={{ view: { kind: "master", answer: fixtures.master }, error: fixtures.taken }} />

<Story name="Made" args={{ view: { kind: "made", next: "/" } }} />

<Story name="Claimed already" args={{ view: { kind: "done", answer: fixtures.done } }} />

<Story name="Not claimed here" args={{ view: { kind: "not_here", answer: fixtures.notHere } }} />
