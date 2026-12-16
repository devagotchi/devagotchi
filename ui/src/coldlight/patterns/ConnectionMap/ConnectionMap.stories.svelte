<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import ConnectionMap from "./ConnectionMap.svelte";
  import { meta } from "./ConnectionMap.variants.ts";

  const { Story } = defineMeta({
    title: "Patterns/ConnectionMap",
    component: ConnectionMap,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const person = { id: "you", title: "You", detail: "Signed in" };
  const hub = { id: "hub", title: "Devagotchi", detail: "app.devagotchi.com" };
  const apps = [
    { id: "claude", title: "Claude", detail: "Connected" },
    { id: "codex", title: "Codex", detail: "Connected" },
  ];
  const machines = [
    { id: "dabo", title: "dabo", detail: "Online", live: true },
    { id: "build-box", title: "build-box", detail: "Offline", live: false },
  ];
</script>

<Story name="Compact" asChild>
  <ConnectionMap label="Your setup" summary="You, 2 AI apps, the hub and 2 machines, 1 online" {person} {apps} {hub} {machines} />
</Story>

<Story name="Tall, nothing connected yet" asChild>
  <ConnectionMap label="Your setup" summary="You and the hub: connect an AI app and add a machine" {person} apps={[]} {hub} machines={[]} height="tall" />
</Story>
