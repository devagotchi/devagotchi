<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import CallsView from "./CallsView.svelte";
  import { exportFailed, made, off, on, release, signedOut, tokens } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Calls",
    component: CallsView,
  });
</script>

<Story name="Loading" asChild>
  <CallsView view={{ kind: "loading" }} />
</Story>

<Story name="Dev stats off" asChild>
  <CallsView view={{ kind: "shown", stats: off, tokens }} ontoggle={() => {}} onexport={() => {}} />
</Story>

<Story name="Dev stats on" asChild>
  <CallsView view={{ kind: "shown", stats: on, tokens }} ontoggle={() => {}} onexport={() => {}} />
</Story>

<Story name="Release build" asChild>
  <CallsView view={{ kind: "shown", stats: release, tokens }} ontoggle={() => {}} onexport={() => {}} />
</Story>

<Story name="Exporting" asChild>
  <CallsView view={{ kind: "shown", stats: on, tokens, exported: { kind: "making" } }} />
</Story>

<Story name="Exported" asChild>
  <CallsView
    view={{ kind: "shown", stats: on, tokens, exported: { kind: "made", made, canShare: true } }}
    onsave={() => {}}
    onshare={() => {}}
  />
</Story>

<Story name="Export failed" asChild>
  <CallsView view={{ kind: "shown", stats: on, tokens, exported: { kind: "refused", error: exportFailed } }} onexport={() => {}} />
</Story>

<Story name="Refused" asChild>
  <CallsView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>
