<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { ApiError } from "../../../../../api/call.ts";
  import FlagsView from "./FlagsView.svelte";
  import { flags, nearTheirDay, readOnly, untouched } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Flags", component: FlagsView });

  const nav: PageNav = {
    section: "Settings",
    label: "Settings pages",
    tabs: [
      { id: "service", label: "Service", href: "#service" },
      { id: "updates", label: "Updates", href: "#updates" },
      { id: "flags", label: "Flags", href: "#flags", current: true },
    ],
  };

  const notFound = new ApiError("not_found", "Nothing here.", "/", 404);
  const elsewhere = new ApiError("changed_elsewhere", "tenancy.sign_up is changed on its own page. Nothing was changed.", "/cloud/signups/waiting#sign-up", 409);
</script>

<Story name="Reading" args={{ view: { kind: "loading" }, nav }} />
<Story name="Every flag" args={{ view: { kind: "shown", answer: flags }, nav }} />
<Story name="Read only" args={{ view: { kind: "shown", answer: readOnly }, nav }} />
<Story name="Due soon and past their day" args={{ view: { kind: "shown", answer: nearTheirDay }, nav }} />
<Story name="Nobody changed one yet" args={{ view: { kind: "shown", answer: untouched }, nav }} />
<Story name="Saving" args={{ view: { kind: "shown", answer: flags, busy: "notify.push" }, nav }} />
<Story name="Changed" args={{ view: { kind: "shown", answer: flags, saved: "notify.push" }, nav }} />
<Story name="Change refused" args={{ view: { kind: "shown", answer: flags, error: { key: "tenancy.sign_up", error: elsewhere } }, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: notFound }, nav }} />
