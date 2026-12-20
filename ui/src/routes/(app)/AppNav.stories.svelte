<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import AppNav from "./AppNav.svelte";
  import type { DomainMeta } from "./domain.ts";
  import { everyPermission } from "../(cloud)/section.ts";
  import { domainsOf } from "./shell.ts";

  const domains = domainsOf(import.meta.glob<{ meta: DomainMeta }>("./*/meta.ts", { eager: true }));

  const { Story } = defineMeta({
    title: "Shell/Navigation",
    component: AppNav,
  });
</script>

<Story name="A customer" asChild>
  <AppNav {domains} path="/connections" session={{ signed_in: true, name: "Sam", staff: false, operator: false, settings: false, permissions: [] }} />
</Story>

<Story name="The operator, in the console" asChild>
  <AppNav {domains} path="/home" session={{ signed_in: true, name: "Jesse", staff: true, operator: true, settings: true, permissions: everyPermission }} />
</Story>

<Story name="Signed out" asChild>
  <AppNav {domains} path="/connections" session={{ signed_in: false, name: null, staff: false, operator: false, settings: false, permissions: [] }} />
</Story>
