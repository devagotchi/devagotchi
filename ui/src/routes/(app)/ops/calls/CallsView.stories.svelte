<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import CallsView from "./CallsView.svelte";
  import { bySupport, exportFailed, made, off, on, release, signedOut, tokens } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Calls",
    component: CallsView,
  });

  const nav: PageNav = {
    section: "Ops",
    label: "Ops pages",
    tabs: [
      { id: "tokens", label: "Tokens", href: "#tokens" },
      { id: "calls", label: "Calls", href: "#calls", current: true },
    ],
  };
</script>

<Story name="Loading" asChild>
  <CallsView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="Dev stats off" asChild>
  <CallsView view={{ kind: "shown", stats: off, tokens }} ontoggle={() => {}} onexport={() => {}} {nav} />
</Story>

<Story name="Dev stats on" asChild>
  <CallsView view={{ kind: "shown", stats: on, tokens }} ontoggle={() => {}} onexport={() => {}} {nav} />
</Story>

<Story name="Turned on by support" asChild>
  <CallsView view={{ kind: "shown", stats: bySupport, tokens }} ontoggle={() => {}} onexport={() => {}} {nav} />
</Story>

<Story name="Release build" asChild>
  <CallsView view={{ kind: "shown", stats: release, tokens }} ontoggle={() => {}} onexport={() => {}} {nav} />
</Story>

<Story name="Exporting" asChild>
  <CallsView view={{ kind: "shown", stats: on, tokens, exported: { kind: "making" } }} {nav} />
</Story>

<Story name="Exported" asChild>
  <CallsView
    view={{ kind: "shown", stats: on, tokens, exported: { kind: "made", made, canShare: true } }}
    onsave={() => {}}
    onshare={() => {}}
  />
</Story>

<Story name="Export failed" asChild>
  <CallsView view={{ kind: "shown", stats: on, tokens, exported: { kind: "refused", error: exportFailed } }} onexport={() => {}} {nav} />
</Story>

<Story name="Refused" asChild>
  <CallsView view={{ kind: "refused", error: signedOut }} onnext={() => {}} {nav} />
</Story>
