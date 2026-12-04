<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import AppsView from "./AppsView.svelte";
  import { apps, claude, gone, none, signedOut, turnedOn, unavailable } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Connected apps",
    component: AppsView,
  });
</script>

<Story name="Loading">
  <AppsView view={{ kind: "loading" }} />
</Story>

<Story name="Empty">
  <AppsView view={{ kind: "shown", apps: none }} />
</Story>

<Story name="Full">
  <AppsView view={{ kind: "shown", apps }} onswitch={() => {}} onend={() => {}} />
</Story>

<Story name="Saving">
  <AppsView view={{ kind: "shown", apps, saving: claude.id }} />
</Story>

<Story name="Recorded">
  <AppsView view={{ kind: "shown", apps: turnedOn.apps, recorded: turnedOn.recorded }} onswitch={() => {}} onend={() => {}} />
</Story>

<Story name="Change refused">
  <AppsView view={{ kind: "shown", apps, error: gone }} onretry={() => {}} />
</Story>

<Story name="Refused">
  <AppsView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>

<Story name="Error">
  <AppsView view={{ kind: "refused", error: unavailable }} onretry={() => {}} />
</Story>
