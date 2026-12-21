<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import UpdatesView from "./UpdatesView.svelte";
  import { asked, elsewhere, held, neverRun, newerReady, pinned, rolledBack, stale, staffSees, upToDate } from "./fixtures.ts";
  import { ApiError } from "../../../../../api/call.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/Updates",
    component: UpdatesView,
  });

  const here = "/cloud/settings/updates";
</script>

<Story name="Loading" asChild>
  <UpdatesView view={{ kind: "loading" }} />
</Story>

<Story name="Up to date" asChild>
  <UpdatesView view={{ kind: "shown", answer: upToDate }} />
</Story>

<Story name="A newer version is ready" asChild>
  <UpdatesView view={{ kind: "shown", answer: newerReady }} />
</Story>

<Story name="Updates held" asChild>
  <UpdatesView view={{ kind: "shown", answer: held }} />
</Story>

<Story name="Pinned to one version" asChild>
  <UpdatesView view={{ kind: "shown", answer: pinned }} />
</Story>

<Story name="Last update rolled back" asChild>
  <UpdatesView view={{ kind: "shown", answer: rolledBack }} />
</Story>

<Story name="Updater has not run since" asChild>
  <UpdatesView view={{ kind: "shown", answer: stale }} />
</Story>

<Story name="Updater has not run yet" asChild>
  <UpdatesView view={{ kind: "shown", answer: neverRun }} />
</Story>

<Story name="Asked and waiting for the updater" asChild>
  <UpdatesView view={{ kind: "shown", answer: asked }} />
</Story>

<Story name="Updating now" asChild>
  <UpdatesView view={{ kind: "shown", answer: newerReady, busy: "update_now" }} />
</Story>

<Story name="Saving the channel" asChild>
  <UpdatesView view={{ kind: "shown", answer: upToDate, busy: "channel" }} />
</Story>

<Story name="Channel saved" asChild>
  <UpdatesView view={{ kind: "shown", answer: pinned, done: "channel" }} />
</Story>

<Story name="Roll back confirmation" asChild>
  <UpdatesView view={{ kind: "shown", answer: newerReady }} confirming />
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
  <UpdatesView view={{ kind: "shown", answer: upToDate, stale: new ApiError("hub_unreachable", "The service did not answer.", undefined, 0) }} />
</Story>

<Story name="As staff" asChild>
  <UpdatesView view={{ kind: "shown", answer: staffSees }} />
</Story>

<Story name="Managed elsewhere" asChild>
  <UpdatesView view={{ kind: "shown", answer: elsewhere }} />
</Story>

<Story name="Could not be read" asChild>
  <UpdatesView view={{ kind: "refused", error: new ApiError("not_permitted", "Reading the updates needs a role with service:read.", here, 403) }} />
</Story>
