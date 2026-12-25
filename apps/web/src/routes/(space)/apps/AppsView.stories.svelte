<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import AppsView from "./AppsView.svelte";
  import { apps, claude, gone, none, signedOut, turnedOn, unavailable } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Connected apps",
    component: AppsView,
  });
</script>

<Story name="Loading" asChild>
  <AppsView view={{ kind: "loading" }} />
</Story>

<Story name="Empty" asChild>
  <AppsView view={{ kind: "shown", apps: none }} />
</Story>

<Story name="Full" asChild>
  <AppsView view={{ kind: "shown", apps }} onswitch={() => {}} onend={() => {}} />
</Story>

<Story name="Saving" asChild>
  <AppsView view={{ kind: "shown", apps, saving: claude.id }} />
</Story>

<Story name="Recorded" asChild>
  <AppsView view={{ kind: "shown", apps: turnedOn.apps, recorded: turnedOn.recorded }} onswitch={() => {}} onend={() => {}} />
</Story>

<Story name="Change refused" asChild>
  <AppsView view={{ kind: "shown", apps, error: gone }} onretry={() => {}} />
</Story>

<Story name="Refused" asChild>
  <AppsView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>

<Story name="Error" asChild>
  <AppsView view={{ kind: "refused", error: unavailable }} onretry={() => {}} />
</Story>
