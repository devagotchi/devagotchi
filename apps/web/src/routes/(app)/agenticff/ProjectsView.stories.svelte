<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { ApiError } from "../../../api/call.ts";
  import ProjectsView from "./ProjectsView.svelte";
  import { busy, calm, none, NOW } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Projects", component: ProjectsView });

  const nav: PageNav = { section: "Projects", label: "Projects pages", tabs: [] };
</script>

<Story name="Agents at work, approvals waiting" args={{ view: { kind: "shown", answer: busy }, now: NOW, nav }} />
<Story name="Twenty seconds later" args={{ view: { kind: "shown", answer: busy }, now: NOW + 20_000, nav }} />
<Story name="Nothing waits, nobody working" args={{ view: { kind: "shown", answer: calm }, now: NOW, nav }} />
<Story name="No boards yet" args={{ view: { kind: "shown", answer: none }, now: NOW, nav }} />
<Story name="Reading" args={{ view: { kind: "loading" }, now: NOW, nav }} />
<Story
  name="Signed out"
  args={{ view: { kind: "refused", error: new ApiError("sign_in_required", "Sign in to see your boards.", "/auth/login", 401) }, now: NOW, nav }}
/>
<Story
  name="Could not read"
  args={{
    view: { kind: "refused", error: new ApiError("issuer_unavailable", "The hub could not reach its store just now. Nothing changed; try again.", undefined, 503) },
    now: NOW,
    nav,
  }}
/>
