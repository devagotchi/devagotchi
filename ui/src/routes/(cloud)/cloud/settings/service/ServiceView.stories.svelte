<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import ServiceView from "./ServiceView.svelte";
  import { settings, staffSees } from "./fixtures.ts";
  import { ApiError } from "../../../../../api/call.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/Service settings",
    component: ServiceView,
  });
</script>

<Story name="Loading" asChild>
  <ServiceView view={{ kind: "loading" }} />
</Story>

<Story name="The settings, one pinned by the configuration" asChild>
  <ServiceView view={{ kind: "shown", answer: settings }} />
</Story>

<Story name="Saving passwords" asChild>
  <ServiceView view={{ kind: "shown", answer: settings, saving: "passwords" }} />
</Story>

<Story name="Saved" asChild>
  <ServiceView view={{ kind: "shown", answer: settings, saved: { group: "passwords", changed: ["passwords.min_length"] } }} />
</Story>

<Story name="Refused: out of range" asChild>
  <ServiceView
    view={{
      kind: "shown",
      answer: settings,
      error: {
        group: "passwords",
        error: new ApiError("invalid_settings", "Nothing was saved. Shortest password is 8 to 128 characters.", "/cloud/settings/service", 400),
      },
    }}
  />
</Story>

<Story name="As staff" asChild>
  <ServiceView view={{ kind: "shown", answer: staffSees }} />
</Story>

<Story name="Could not be read" asChild>
  <ServiceView view={{ kind: "refused", error: new ApiError("not_found", "Nothing here.", "/cloud/settings/service", 404) }} />
</Story>
