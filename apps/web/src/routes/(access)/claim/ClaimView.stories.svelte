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

<Story name="Fresh link emailing" args={{ view: { kind: "open", answer: fixtures.open, code: "" }, mail: { kind: "sending" } }} />

<Story name="Fresh link emailed" args={{ view: { kind: "open", answer: fixtures.open, code: "" }, mail: { kind: "sent", minutes: 60 } }} />

<Story
  name="Fresh link already on its way"
  args={{ view: { kind: "open", answer: fixtures.open, code: "" }, mail: { kind: "refused", error: fixtures.alreadySent } }}
/>

<Story
  name="Fresh link asked too often"
  args={{ view: { kind: "open", answer: fixtures.open, code: "" }, mail: { kind: "refused", error: fixtures.tooOften } }}
/>

<Story
  name="Fresh link not sent"
  args={{ view: { kind: "open", answer: fixtures.open, code: "" }, mail: { kind: "refused", error: fixtures.mailFailed } }}
/>

<Story name="No owner address to email" args={{ view: { kind: "open", answer: fixtures.openNoOwner, code: "" } }} />

<Story name="No mail to email with" args={{ view: { kind: "open", answer: fixtures.openNoMail, code: "" } }} />

<Story name="Neither owner address nor mail" args={{ view: { kind: "open", answer: fixtures.openNeither, code: "" } }} />

<Story name="Step two" args={{ view: { kind: "master", answer: fixtures.master } }} />

<Story name="Step two asking fewer names" args={{ view: { kind: "master", answer: fixtures.masterFewer } }} />

<Story name="Step two username taken" args={{ view: { kind: "master", answer: fixtures.master }, error: fixtures.taken }} />

<Story name="Made" args={{ view: { kind: "made", next: "/cloud/overview/setup" } }} />

<Story name="Claimed already" args={{ view: { kind: "done", answer: fixtures.done } }} />

<Story name="Not claimed here" args={{ view: { kind: "not_here", answer: fixtures.notHere } }} />
