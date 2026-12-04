<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import ApproveView from "./ApproveView.svelte";
  import { answer, newAccount, signedOut, toApp, unavailable, unknownApp } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Approve an app",
    component: ApproveView,
  });
</script>

<Story name="Loading">
  <ApproveView view={{ kind: "loading" }} />
</Story>

<Story name="Signed in">
  <ApproveView view={{ kind: "ready", answer }} />
</Story>

<Story name="New account">
  <ApproveView view={{ kind: "ready", answer: newAccount }} />
</Story>

<Story name="Connecting">
  <ApproveView view={{ kind: "ready", answer, sending: true }} />
</Story>

<Story name="Sign in first">
  <ApproveView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>

<Story name="Refused back to the app">
  <ApproveView view={{ kind: "refused", error: toApp }} />
</Story>

<Story name="Unknown app">
  <ApproveView view={{ kind: "refused", error: unknownApp }} onretry={() => {}} />
</Story>

<Story name="Error">
  <ApproveView view={{ kind: "refused", error: unavailable }} onretry={() => {}} />
</Story>
