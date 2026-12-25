<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Waterfall from "./Waterfall.svelte";
  import { meta, type WaterfallStep, type WaterfallWords } from "./Waterfall.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Waterfall",
    component: Waterfall,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const words: WaterfallWords = {
    step: "Step",
    start: "Started",
    took: "Took",
    whole: "A hatched bar was timed as a whole by the process it ran in; it is drawn centred in the step around it.",
    empty: "Nothing was recorded inside this request.",
    kinds: { request: "Request", tool: "Tool call", query: "Query", outside: "Outside call", hop: "Hop", span: "Step" },
  };

  const steps: WaterfallStep[] = [
    { id: "0", name: "POST /mcp", start: 0, duration: 48.2, depth: 0, kind: "request", detail: "200" },
    { id: "1", name: "SELECT auth_sessions", start: 0.6, duration: 1.8, depth: 1, kind: "query" },
    { id: "2", name: "run", start: 3.1, duration: 41.5, depth: 1, kind: "tool", detail: "ok" },
    { id: "3", name: "link", start: 4.4, duration: 38.9, depth: 2, kind: "hop", whole: true },
    { id: "4", name: "broker", start: 12.0, duration: 23.7, depth: 3, kind: "hop", whole: true },
    { id: "5", name: "api.example.com", start: 40.2, duration: 3.6, depth: 2, kind: "outside", detail: "200" },
    { id: "6", name: "INSERT audit_entries", start: 45.1, duration: 2.2, depth: 1, kind: "query" },
    { id: "7", name: "events", start: 46.0, duration: 0.9, depth: 1, kind: "span" },
  ];
</script>

<Story name="A request and its steps" args={{ label: "Request r-9f2c41aa08be71d3", steps, total: 48.2, words }} />
<Story name="Compact" args={{ label: "Call hops", steps: steps.filter((step) => step.kind === "hop" || step.kind === "tool"), total: 41.5, words, density: "compact" }} />
<Story name="Nothing inside" args={{ label: "Request r-1", steps: [], words }} />
