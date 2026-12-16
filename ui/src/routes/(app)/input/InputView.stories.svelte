<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import InputView from "./InputView.svelte";
  import { choiceAndSecret, done, expired, keyKept, keyRefused, notYours, resendKey, signedOut, unavailable } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Input",
    component: InputView,
  });
</script>

<Story name="Loading" asChild>
  <InputView view={{ kind: "loading" }} />
</Story>

<Story name="Asking for a key" asChild>
  <InputView view={{ kind: "asking", request: resendKey }} onanswer={() => {}} />
</Story>

<Story name="A key kept already" asChild>
  <InputView view={{ kind: "asking", request: keyKept }} onanswer={() => {}} />
</Story>

<Story name="A choice and a key" asChild>
  <InputView view={{ kind: "asking", request: choiceAndSecret }} onanswer={() => {}} />
</Story>

<Story name="Sending" asChild>
  <InputView view={{ kind: "asking", request: resendKey, sending: true }} />
</Story>

<Story name="Key refused" asChild>
  <InputView view={{ kind: "asking", request: resendKey, error: keyRefused }} onanswer={() => {}} onretry={() => {}} />
</Story>

<Story name="Answered" asChild>
  <InputView view={{ kind: "answered", request: resendKey, answered: done }} />
</Story>

<Story name="Signed out" asChild>
  <InputView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>

<Story name="Not yours" asChild>
  <InputView view={{ kind: "refused", error: notYours }} onretry={() => {}} />
</Story>

<Story name="Expired" asChild>
  <InputView view={{ kind: "refused", error: expired }} onretry={() => {}} />
</Story>

<Story name="Error" asChild>
  <InputView view={{ kind: "refused", error: unavailable }} onretry={() => {}} />
</Story>
