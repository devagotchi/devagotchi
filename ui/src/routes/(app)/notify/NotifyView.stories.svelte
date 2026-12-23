<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { ApiError } from "../../../api/call.ts";
  import NotifyView from "./NotifyView.svelte";
  import { content } from "./content.ts";
  import { firstDevice, notifying, notifyingTwo, silentHub } from "./fixtures.ts";
  import { deviceOf } from "./state.ts";

  const { Story } = defineMeta({ title: "Pages/Notifications", component: NotifyView });

  const nav: PageNav = { section: "Notifications", label: "Notifications pages", tabs: [] };
</script>

<Story name="Off: the first device" args={{ nav, view: { kind: "shown", device: deviceOf(firstDevice, "ready", "off"), key: "k" } }} />
<Story name="On here" args={{ nav, view: { kind: "shown", device: deviceOf(notifyingTwo, "ready", "on"), key: "k" } }} />
<Story name="Turning on" args={{ nav, view: { kind: "shown", device: deviceOf(notifying, "ready", "off"), key: "k" }, busy: true }} />
<Story
  name="The test went out"
  args={{ nav, view: { kind: "shown", device: deviceOf(notifyingTwo, "ready", "on"), key: "k" }, outcome: { kind: "tested", phones: 2 } }}
/>
<Story
  name="The test found no device"
  args={{
    nav,
    view: { kind: "shown", device: deviceOf(notifying, "ready", "on"), key: "k" },
    outcome: { kind: "failed", title: content.refusals.no_phone ?? content.failed.test, message: "Turn on notifications for this phone first; then the test reaches it." },
  }}
/>
<Story name="iPhone: Home Screen first" args={{ nav, view: { kind: "shown", device: deviceOf(notifying, "home-screen", undefined), key: "k" } }} />
<Story name="Blocked for this site" args={{ nav, view: { kind: "shown", device: { kind: "blocked", phones: 1 }, key: "k" } }} />
<Story name="The hub sends none" args={{ nav, view: { kind: "shown", device: deviceOf(silentHub, "ready", undefined), key: null } }} />
<Story name="Reading" args={{ nav, view: { kind: "loading" } }} />
<Story
  name="Not available yet"
  args={{ nav, view: { kind: "refused", error: new ApiError("not_available", "Phone notifications are not available on this hub yet. What waits for you is on Asks.", "Nothing to do: it comes to this hub once it is finished.", 404) } }}
/>
<Story
  name="Could not read"
  args={{ nav, view: { kind: "refused", error: new ApiError("issuer_unavailable", "The hub could not reach its store just now. Nothing changed; try again.", "/home", 503) } }}
/>
