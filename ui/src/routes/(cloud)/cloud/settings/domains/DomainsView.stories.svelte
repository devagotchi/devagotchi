<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import DomainsView from "./DomainsView.svelte";
  import { added, addressOnly, listed, staffSees } from "./fixtures.ts";
  import { ApiError } from "../../../../../api/call.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/Domains",
    component: DomainsView,
  });

  const here = "/cloud/settings/domains";
</script>

<Story name="Loading" asChild>
  <DomainsView view={{ kind: "loading" }} />
</Story>

<Story name="Every name with its proof" asChild>
  <DomainsView view={{ kind: "shown", answer: listed }} />
</Story>

<Story name="The address alone" asChild>
  <DomainsView view={{ kind: "shown", answer: addressOnly }} />
</Story>

<Story name="Staff see it and change none" asChild>
  <DomainsView view={{ kind: "shown", answer: staffSees }} />
</Story>

<Story name="Adding a name" asChild>
  <DomainsView view={{ kind: "shown", answer: listed, busy: { action: "add", name: "panel.example.sh" } }} />
</Story>

<Story name="Checking a name" asChild>
  <DomainsView view={{ kind: "shown", answer: listed, busy: { action: "check", name: "ops.example.com" } }} />
</Story>

<Story name="A name added" asChild>
  <DomainsView view={{ kind: "shown", answer: added.hosts, recorded: added.recorded }} />
</Story>

<Story name="Removing a name confirmed first" asChild>
  <DomainsView view={{ kind: "shown", answer: listed }} removing="whatever-it-becomes.sh" />
</Story>

<Story name="A change refused" asChild>
  <DomainsView
    view={{
      kind: "shown",
      answer: listed,
      error: new ApiError("name_from_install", "app.example.com comes from the install's config, which gives it back at every start", here, 409),
    }}
  />
</Story>

<Story name="Refused" asChild>
  <DomainsView
    view={{ kind: "refused", error: new ApiError("sign_in_required", "Sign in as someone who runs this hub to see its names.", "/auth/login?return_to=%2Fcloud%2Fsettings%2Fdomains", 401) }}
  />
</Story>
