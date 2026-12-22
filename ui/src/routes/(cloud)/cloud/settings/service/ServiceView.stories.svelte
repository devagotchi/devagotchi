<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import ServiceView from "./ServiceView.svelte";
  import { settings, staffSees } from "./fixtures.ts";
  import { ApiError } from "../../../../../api/call.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/Service settings",
    component: ServiceView,
  });

  const nav: PageNav = {
    section: "Settings",
    label: "Settings pages",
    tabs: [
      { id: "service", label: "Service", href: "#service", current: true },
      { id: "providers", label: "Providers", href: "#providers" },
      { id: "dns", label: "DNS records", href: "#dns" },
      { id: "updates", label: "Updates", href: "#updates" },
      { id: "sign-in", label: "Sign-in", href: "#sign-in" },
      { id: "email", label: "Email", href: "#email" },
    ],
  };
</script>

<Story name="Loading" asChild>
  <ServiceView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="The settings, one pinned by the configuration" asChild>
  <ServiceView view={{ kind: "shown", answer: settings }} {nav} />
</Story>

<Story name="Saving passwords" asChild>
  <ServiceView view={{ kind: "shown", answer: settings, saving: "passwords" }} {nav} />
</Story>

<Story name="Saved" asChild>
  <ServiceView view={{ kind: "shown", answer: settings, saved: { group: "passwords", changed: ["passwords.min_length"] } }} {nav} />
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
  <ServiceView view={{ kind: "shown", answer: staffSees }} {nav} />
</Story>

<Story name="Could not be read" asChild>
  <ServiceView view={{ kind: "refused", error: new ApiError("not_found", "Nothing here.", "/cloud/settings/service", 404) }} {nav} />
</Story>
