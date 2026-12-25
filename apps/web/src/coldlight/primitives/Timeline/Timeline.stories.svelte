<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Badge from "../Badge/Badge.svelte";
  import Timeline from "./Timeline.svelte";
  import { meta, type TimelineTone } from "./Timeline.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Timeline",
    component: Timeline,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  interface Run {
    id: string;
    what: string;
    when: string;
    why?: string;
    tone: TimelineTone;
  }

  const runs: Run[] = [
    { id: "r5", what: "Failed", when: "10 minutes ago", why: "The new version did not start within two minutes.", tone: "danger" },
    { id: "r4", what: "Rolled back", when: "2 hours ago", why: "The new version answered unhealthy, so the one before runs again.", tone: "warning" },
    { id: "r3", what: "Held", when: "yesterday", tone: "pending" },
    { id: "r2", what: "Deployed", when: "2 days ago", tone: "success" },
    { id: "r1", what: "No change", when: "3 days ago", tone: "neutral" },
  ];
  const key = (run: Run) => run.id;
  const tone = (run: Run) => run.tone;
</script>

{#snippet run(entry: Run)}
  <Badge tone={entry.tone}>{entry.what}</Badge>
  {entry.when}
  {#if entry.why}<p>{entry.why}</p>{/if}
{/snippet}

<Story name="Every tone" asChild>
  <Timeline items={runs} {key} {tone} item={run} label="Update history" />
</Story>

<Story name="Empty" asChild>
  <Timeline items={[]} {key} {tone} item={run} label="Update history">
    {#snippet empty()}
      <p>Nothing has happened yet. Each update is listed here, newest first.</p>
    {/snippet}
  </Timeline>
</Story>

<Story name="One event" asChild>
  <Timeline items={runs.slice(3, 4)} {key} {tone} item={run} label="Update history" />
</Story>
