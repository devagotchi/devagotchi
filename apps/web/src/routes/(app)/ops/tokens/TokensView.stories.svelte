<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import TokensView from "./TokensView.svelte";
  import { call, empty, lists, notKept, signedOut, tokens, unavailable } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Tokens",
    component: TokensView,
  });

  const nav: PageNav = {
    section: "Ops",
    label: "Ops pages",
    tabs: [
      { id: "tokens", label: "Tokens", href: "#tokens", current: true },
      { id: "calls", label: "Calls", href: "#calls" },
    ],
  };
</script>

<Story name="Loading" asChild>
  <TokensView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="Empty" asChild>
  <TokensView view={{ kind: "shown", tokens: empty, lists }} onwindow={() => {}} {nav} />
</Story>

<Story name="Full" asChild>
  <TokensView view={{ kind: "shown", tokens, lists }} onwindow={() => {}} onopen={() => {}} {nav} />
</Story>

<Story name="Refused" asChild>
  <TokensView view={{ kind: "refused", error: signedOut }} onnext={() => {}} {nav} />
</Story>

<Story name="Error" asChild>
  <TokensView view={{ kind: "refused", error: unavailable }} onretry={() => {}} {nav} />
</Story>

<Story name="Measuring again" asChild>
  <TokensView view={{ kind: "shown", tokens, lists, reloading: true }} {nav} />
</Story>

<Story name="Call opening" asChild>
  <TokensView view={{ kind: "shown", tokens, lists, call: { kind: "loading", seq: 401 } }} {nav} />
</Story>

<Story name="Call detail" asChild>
  <TokensView view={{ kind: "shown", tokens, lists, call: { kind: "shown", detail: call } }} onclose={() => {}} onopen={() => {}} {nav} />
</Story>

<Story name="Call not kept" asChild>
  <TokensView view={{ kind: "shown", tokens, lists, call: { kind: "refused", seq: 12, error: notKept } }} onclose={() => {}} {nav} />
</Story>
