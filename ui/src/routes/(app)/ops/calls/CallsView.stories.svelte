<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import CallsView from "./CallsView.svelte";
  import { exportFailed, made, off, on, release, signedOut, tokens } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Calls",
    component: CallsView,
  });
</script>

<Story name="Loading">
  <CallsView view={{ kind: "loading" }} />
</Story>

<Story name="Dev stats off">
  <CallsView view={{ kind: "shown", stats: off, tokens }} ontoggle={() => {}} onexport={() => {}} />
</Story>

<Story name="Dev stats on">
  <CallsView view={{ kind: "shown", stats: on, tokens }} ontoggle={() => {}} onexport={() => {}} />
</Story>

<Story name="Release build">
  <CallsView view={{ kind: "shown", stats: release, tokens }} ontoggle={() => {}} onexport={() => {}} />
</Story>

<Story name="Exporting">
  <CallsView view={{ kind: "shown", stats: on, tokens, exported: { kind: "making" } }} />
</Story>

<Story name="Exported">
  <CallsView
    view={{ kind: "shown", stats: on, tokens, exported: { kind: "made", made, canShare: true } }}
    onsave={() => {}}
    onshare={() => {}}
  />
</Story>

<Story name="Export failed">
  <CallsView view={{ kind: "shown", stats: on, tokens, exported: { kind: "refused", error: exportFailed } }} onexport={() => {}} />
</Story>

<Story name="Refused">
  <CallsView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>
