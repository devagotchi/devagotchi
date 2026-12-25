<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import UpdatesView from "./UpdatesView.svelte";
  import { asked, elsewhere, held, neverRun, newerReady, pinned, rolledBack, stale, staffSees, upToDate } from "./fixtures.ts";
  import { ApiError } from "../../../../../api/call.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/Updates",
    component: UpdatesView,
  });

  const nav: PageNav = {
    section: "Settings",
    label: "Settings pages",
    tabs: [
      { id: "service", label: "Service", href: "#service" },
      { id: "providers", label: "Providers", href: "#providers" },
      { id: "dns", label: "DNS records", href: "#dns" },
      { id: "updates", label: "Updates", href: "#updates", current: true },
      { id: "sign-in", label: "Sign-in", href: "#sign-in" },
      { id: "email", label: "Email", href: "#email" },
    ],
  };

  const here = "/cloud/settings/updates";
</script>

<Story name="Loading" asChild>
  <UpdatesView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="Up to date" asChild>
  <UpdatesView view={{ kind: "shown", answer: upToDate }} {nav} />
</Story>

<Story name="A newer version is ready" asChild>
  <UpdatesView view={{ kind: "shown", answer: newerReady }} {nav} />
</Story>

<Story name="Updates held" asChild>
  <UpdatesView view={{ kind: "shown", answer: held }} {nav} />
</Story>

<Story name="Pinned to one version" asChild>
  <UpdatesView view={{ kind: "shown", answer: pinned }} {nav} />
</Story>

<Story name="Last update rolled back" asChild>
  <UpdatesView view={{ kind: "shown", answer: rolledBack }} {nav} />
</Story>

<Story name="Updater has not run since" asChild>
  <UpdatesView view={{ kind: "shown", answer: stale }} {nav} />
</Story>

<Story name="Updater has not run yet" asChild>
  <UpdatesView view={{ kind: "shown", answer: neverRun }} {nav} />
</Story>

<Story name="Asked and waiting for the updater" asChild>
  <UpdatesView view={{ kind: "shown", answer: asked }} {nav} />
</Story>

<Story name="Updating now" asChild>
  <UpdatesView view={{ kind: "shown", answer: newerReady, busy: "update_now" }} {nav} />
</Story>

<Story name="Saving the channel" asChild>
  <UpdatesView view={{ kind: "shown", answer: upToDate, busy: "channel" }} {nav} />
</Story>

<Story name="Channel saved" asChild>
  <UpdatesView view={{ kind: "shown", answer: pinned, done: "channel" }} {nav} />
</Story>

<Story name="Roll back confirmation" asChild>
  <UpdatesView view={{ kind: "shown", answer: newerReady }} confirming {nav} />
</Story>

<Story name="Refused a version to pin" asChild>
  <UpdatesView
    view={{
      kind: "shown",
      answer: pinned,
      error: { change: "channel", error: new ApiError("invalid_tag", "v0.2 is not a version: write it as vX.Y.Z, such as v0.2.0.", here, 400) },
    }}
  />
</Story>

<Story name="Refused nothing to roll back" asChild>
  <UpdatesView
    view={{
      kind: "shown",
      answer: neverRun,
      error: { change: "roll_back", error: new ApiError("nothing_to_roll_back", "No earlier version has run on this server.", here, 409) },
    }}
  />
</Story>

<Story name="Could not read again" asChild>
  <UpdatesView view={{ kind: "shown", answer: upToDate, stale: new ApiError("hub_unreachable", "The service did not answer.", undefined, 0) }} {nav} />
</Story>

<Story name="As staff" asChild>
  <UpdatesView view={{ kind: "shown", answer: staffSees }} {nav} />
</Story>

<Story name="Managed elsewhere" asChild>
  <UpdatesView view={{ kind: "shown", answer: elsewhere }} {nav} />
</Story>

<Story name="Could not be read" asChild>
  <UpdatesView view={{ kind: "refused", error: new ApiError("not_permitted", "Reading the updates needs a role with service:read.", here, 403) }} {nav} />
</Story>
