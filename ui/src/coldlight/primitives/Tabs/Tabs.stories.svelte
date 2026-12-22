<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Tabs from "./Tabs.svelte";
  import { meta, type Tab } from "./Tabs.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Tabs",
    component: Tabs,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const views: Tab[] = [
    { id: "overview", label: "Overview" },
    { id: "sessions", label: "Sessions" },
    { id: "logs", label: "Logs" },
  ];

  const withDisabled: Tab[] = [
    { id: "overview", label: "Overview" },
    { id: "gui", label: "GUI sessions", disabled: true },
    { id: "logs", label: "Logs" },
  ];

  const many: Tab[] = [
    "Overview",
    "Sessions",
    "GUI sessions",
    "Logs",
    "Grants",
    "Requests",
    "Role bindings",
    "Audit",
    "Settings",
  ].map((label) => ({ id: label.toLowerCase().replace(/ /g, "-"), label }));

  // Links: each tab its own address; the story's frame never follows them.
  const pages: Tab[] = [
    { id: "service", label: "Service", href: "#service" },
    { id: "providers", label: "Providers", href: "#providers", current: true },
    { id: "dns", label: "Domain", href: "#dns" },
  ];

  const manyPages: Tab[] = ["Service", "Providers", "Domain", "Updates", "Sign-in", "Email", "Measurements"].map((label) => ({
    id: label.toLowerCase(),
    label,
    href: `#${label.toLowerCase()}`,
    current: label === "Email",
  }));
</script>

{#snippet viewPanel(id: string)}
  <p>The {id} view of office-pc.</p>
{/snippet}

<Story name="Default" asChild>
  <Tabs label="Machine views" tabs={views} panel={viewPanel} />
</Story>

<Story name="Second tab selected" asChild>
  <Tabs label="Machine views" tabs={views} selected="sessions" panel={viewPanel} />
</Story>

<Story name="With a disabled tab" asChild>
  <Tabs label="Machine views" tabs={withDisabled} panel={viewPanel} />
</Story>

<Story name="More tabs than fit, scrolling inside" asChild>
  <div style:max-inline-size="40ch">
    <Tabs label="Machine views" tabs={many} selected="audit" panel={viewPanel} />
  </div>
</Story>

<Story name="Links to a section's pages" asChild>
  <Tabs kind="links" label="Settings pages" tabs={pages} />
</Story>

<Story name="Links on a phone, the current one scrolled into view" asChild>
  <div style:max-inline-size="36ch">
    <Tabs kind="links" label="Settings pages" tabs={manyPages} />
  </div>
</Story>
