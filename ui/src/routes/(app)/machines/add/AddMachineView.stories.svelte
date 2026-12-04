<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import AddMachineView from "./AddMachineView.svelte";
  import { added, knowledge, limit, nameTaken, notEnrolled, offline, online, revoked, signedOut, silent, withCode } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Add a machine",
    component: AddMachineView,
  });
</script>

<Story name="Choose a system">
  <AddMachineView view={{ kind: "choose" }} onadd={() => {}} />
</Story>

<Story name="Choose, with the help beside it">
  <AddMachineView view={{ kind: "choose" }} {knowledge} onadd={() => {}} />
</Story>

<Story name="Waiting, with a fact">
  <AddMachineView view={{ kind: "waiting", system: "linux", added, ready: notEnrolled }} {knowledge} />
</Story>

<Story name="Getting its line">
  <AddMachineView view={{ kind: "choose", adding: true }} />
</Story>

<Story name="Name taken">
  <AddMachineView view={{ kind: "choose", error: nameTaken }} onadd={() => {}} onrestart={() => {}} />
</Story>

<Story name="Waiting for its code">
  <AddMachineView view={{ kind: "waiting", system: "linux", added, ready: notEnrolled }} />
</Story>

<Story name="Waiting, line with its own code">
  <AddMachineView view={{ kind: "waiting", system: "windows", added: withCode }} />
</Story>

<Story name="Waiting for it to come online">
  <AddMachineView view={{ kind: "waiting", system: "macos", added, ready: offline }} />
</Story>

<Story name="Connected, broker silent">
  <AddMachineView view={{ kind: "waiting", system: "linux", added, ready: silent, unreachable: true }} />
</Story>

<Story name="Online">
  <AddMachineView view={{ kind: "online", system: "linux", added, ready: online }} onrestart={() => {}} />
</Story>

<Story name="Timed out">
  <AddMachineView view={{ kind: "timed_out", system: "linux", added, ready: notEnrolled }} onrestart={() => {}} />
</Story>

<Story name="Revoked">
  <AddMachineView view={{ kind: "timed_out", system: "linux", added, ready: revoked }} onrestart={() => {}} />
</Story>

<Story name="Refused">
  <AddMachineView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>

<Story name="At its limit">
  <AddMachineView view={{ kind: "choose", error: limit }} onnext={() => {}} />
</Story>
