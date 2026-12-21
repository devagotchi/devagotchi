<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Heartbeat from "./Heartbeat.svelte";
  import { meta } from "./Heartbeat.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Heartbeat",
    component: Heartbeat,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const details: Record<keyof typeof meta.variants.state.values, string> = {
    live: "last heartbeat 12 s ago",
    silent: "no heartbeat yet",
    lapsed: "stopped answering 3 min ago",
  };
  const states = Object.keys(meta.variants.state.values) as Array<keyof typeof meta.variants.state.values>;
</script>

<Story name="Every variant" asChild>
  {#each states as state (state)}
    <p><Heartbeat who="claude" detail={details[state]} {state} /></p>
  {/each}
</Story>

<Story name="Name only" args={{ who: "codex" }} />

<Story name="A long name in a narrow column" asChild>
  <div style:max-inline-size="24ch">
    <Heartbeat who="build-agent-on-the-office-server" detail="last heartbeat 4 s ago" datetime="2026-12-20T10:00:00.000Z" />
  </div>
</Story>
