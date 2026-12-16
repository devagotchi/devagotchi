<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import TokensView from "./TokensView.svelte";
  import { call, empty, lists, notKept, signedOut, tokens, unavailable } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Tokens",
    component: TokensView,
  });
</script>

<Story name="Loading" asChild>
  <TokensView view={{ kind: "loading" }} />
</Story>

<Story name="Empty" asChild>
  <TokensView view={{ kind: "shown", tokens: empty, lists }} onwindow={() => {}} />
</Story>

<Story name="Full" asChild>
  <TokensView view={{ kind: "shown", tokens, lists }} onwindow={() => {}} onopen={() => {}} />
</Story>

<Story name="Refused" asChild>
  <TokensView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>

<Story name="Error" asChild>
  <TokensView view={{ kind: "refused", error: unavailable }} onretry={() => {}} />
</Story>

<Story name="Measuring again" asChild>
  <TokensView view={{ kind: "shown", tokens, lists, reloading: true }} />
</Story>

<Story name="Call opening" asChild>
  <TokensView view={{ kind: "shown", tokens, lists, call: { kind: "loading", seq: 401 } }} />
</Story>

<Story name="Call detail" asChild>
  <TokensView view={{ kind: "shown", tokens, lists, call: { kind: "shown", detail: call } }} onclose={() => {}} onopen={() => {}} />
</Story>

<Story name="Call not kept" asChild>
  <TokensView view={{ kind: "shown", tokens, lists, call: { kind: "refused", seq: 12, error: notKept } }} onclose={() => {}} />
</Story>
