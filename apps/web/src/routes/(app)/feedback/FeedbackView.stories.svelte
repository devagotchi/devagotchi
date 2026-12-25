<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import FeedbackView from "./FeedbackView.svelte";
  import { email, form, github, nowhere, signedOut, unavailable } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Feedback",
    component: FeedbackView,
  });
</script>

<Story name="Loading" asChild>
  <FeedbackView view={{ kind: "loading" }} />
</Story>

<Story name="To a GitHub issue" asChild>
  <FeedbackView view={{ kind: "ready", draft: github }} onsend={() => {}} />
</Story>

<Story name="To an email" asChild>
  <FeedbackView view={{ kind: "ready", draft: email }} onsend={() => {}} />
</Story>

<Story name="To a web form" asChild>
  <FeedbackView view={{ kind: "ready", draft: form }} onsend={() => {}} oncopy={() => {}} />
</Story>

<Story name="Nowhere to send" asChild>
  <FeedbackView view={{ kind: "ready", draft: nowhere }} oncopy={() => {}} />
</Story>

<Story name="Signed out" asChild>
  <FeedbackView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>

<Story name="Error" asChild>
  <FeedbackView view={{ kind: "refused", error: unavailable }} onretry={() => {}} />
</Story>
