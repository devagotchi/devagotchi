<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { ApiError } from "../../../../../api/call.ts";
  import InstallsView from "./InstallsView.svelte";
  import { none, off, week } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Installs", component: InstallsView });

  const nav: PageNav = { section: "Installation", label: "Installation pages", tabs: [{ id: "installs", label: "Installs", href: "#installs", current: true }] };
  const refused = new ApiError("not_permitted", "Your role does not include service:read. Nothing was changed.", "/cloud/customers/accounts", 403);
</script>

<Story name="A week of installs" args={{ view: { kind: "shown", answer: week }, days: 7, nav }} />
<Story name="Before the first report" args={{ view: { kind: "shown", answer: none }, days: 7, nav }} />
<Story name="A hub that takes no reports" args={{ view: { kind: "shown", answer: off }, days: 30, nav }} />
<Story name="Reading" args={{ view: { kind: "loading" }, days: 30, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: refused }, days: 30, nav }} />
