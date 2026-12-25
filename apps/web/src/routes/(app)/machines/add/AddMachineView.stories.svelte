<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import AddMachineView from "./AddMachineView.svelte";
  import { added, knowledge, limit, nameTaken, notEnrolled, offline, online, revoked, signedOut, silent, withCode } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Add a machine",
    component: AddMachineView,
  });

  const nav: PageNav = {
    section: "Machines",
    label: "Machines pages",
    tabs: [
      { id: "add", label: "Add a machine", href: "#add", current: true },
    ],
  };
</script>

<Story name="Choose a system" asChild>
  <AddMachineView view={{ kind: "choose" }} onadd={() => {}} {nav} />
</Story>

<Story name="Choose, with the help beside it" asChild>
  <AddMachineView view={{ kind: "choose" }} {knowledge} onadd={() => {}} {nav} />
</Story>

<Story name="Waiting, with a fact" asChild>
  <AddMachineView view={{ kind: "waiting", system: "linux", added, ready: notEnrolled }} {knowledge} {nav} />
</Story>

<Story name="Getting its line" asChild>
  <AddMachineView view={{ kind: "choose", adding: true }} {nav} />
</Story>

<Story name="Name taken" asChild>
  <AddMachineView view={{ kind: "choose", error: nameTaken }} onadd={() => {}} onrestart={() => {}} {nav} />
</Story>

<Story name="Waiting for its code" asChild>
  <AddMachineView view={{ kind: "waiting", system: "linux", added, ready: notEnrolled }} {nav} />
</Story>

<Story name="Waiting, line with its own code" asChild>
  <AddMachineView view={{ kind: "waiting", system: "windows", added: withCode }} {nav} />
</Story>

<Story name="Waiting for it to come online" asChild>
  <AddMachineView view={{ kind: "waiting", system: "macos", added, ready: offline }} {nav} />
</Story>

<Story name="Connected, broker silent" asChild>
  <AddMachineView view={{ kind: "waiting", system: "linux", added, ready: silent, unreachable: true }} {nav} />
</Story>

<Story name="Online" asChild>
  <AddMachineView view={{ kind: "online", system: "linux", added, ready: online }} onrestart={() => {}} {nav} />
</Story>

<Story name="Timed out" asChild>
  <AddMachineView view={{ kind: "timed_out", system: "linux", added, ready: notEnrolled }} onrestart={() => {}} {nav} />
</Story>

<Story name="Revoked" asChild>
  <AddMachineView view={{ kind: "timed_out", system: "linux", added, ready: revoked }} onrestart={() => {}} {nav} />
</Story>

<Story name="Refused" asChild>
  <AddMachineView view={{ kind: "refused", error: signedOut }} onnext={() => {}} {nav} />
</Story>

<Story name="At its limit" asChild>
  <AddMachineView view={{ kind: "choose", error: limit }} onnext={() => {}} {nav} />
</Story>
