<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import FieldsView from "./FieldsView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Sign-up fields", component: FieldsView });

  const nav: PageNav = {
    section: "Settings",
    label: "Settings pages",
    tabs: [
      { id: "service", label: "Service", href: "#service" },
      { id: "flags", label: "Flags", href: "#flags" },
      { id: "fields", label: "Sign-up fields", href: "#fields", current: true },
    ],
  };
</script>

<Story name="Reading" args={{ view: { kind: "loading" }, nav }} />
<Story name="As it ships" args={{ view: { kind: "shown", answer: fixtures.defaults }, nav }} />
<Story name="A plan with fields of its own" args={{ view: { kind: "shown", answer: fixtures.changed }, nav }} />
<Story name="Changes not saved yet" args={{ view: { kind: "shown", answer: fixtures.defaults }, nav, start: { "customer/first_name": "asked", "customer:pro/age": "not_asked" } }} />
<Story name="Read only" args={{ view: { kind: "shown", answer: fixtures.readOnly }, nav }} />
<Story name="Saving" args={{ view: { kind: "shown", answer: fixtures.changed, saving: true }, nav }} />
<Story name="Saved" args={{ view: { kind: "shown", answer: fixtures.changed, saved: 2 }, nav }} />
<Story name="A locked field refused" args={{ view: { kind: "shown", answer: fixtures.defaults, error: fixtures.locked }, nav }} />
<Story name="Not permitted" args={{ view: { kind: "shown", answer: fixtures.readOnly, error: fixtures.notPermitted }, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: fixtures.notFound }, nav }} />
<Story name="The store is away" args={{ view: { kind: "refused", error: fixtures.store }, nav }} />
