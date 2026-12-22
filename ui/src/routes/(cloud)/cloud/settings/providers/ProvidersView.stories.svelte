<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import ProvidersView from "./ProvidersView.svelte";
  import { freshProviders, providersAnswer, staffProviders } from "./fixtures.ts";
  import { ApiError } from "../../../../../api/call.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/Providers",
    component: ProvidersView,
  });

  const nav: PageNav = {
    section: "Settings",
    label: "Settings pages",
    tabs: [
      { id: "service", label: "Service", href: "#service" },
      { id: "providers", label: "Providers", href: "#providers", current: true },
      { id: "dns", label: "DNS records", href: "#dns" },
      { id: "updates", label: "Updates", href: "#updates" },
      { id: "sign-in", label: "Sign-in", href: "#sign-in" },
      { id: "email", label: "Email", href: "#email" },
    ],
  };
</script>

<Story name="Loading" asChild>
  <ProvidersView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="Nothing connected yet" asChild>
  <ProvidersView view={{ kind: "shown", answer: freshProviders }} {nav} />
</Story>

<Story name="Cloudflare in use" asChild>
  <ProvidersView view={{ kind: "shown", answer: providersAnswer, recorded: "Connected Cloudflare (Cloudflare), in use.", check: { ok: true, message: "Cloudflare accepted these credentials.", at: 1797000000 } }} {nav} />
</Story>

<Story name="The provider refused the key" asChild>
  <ProvidersView
    view={{
      kind: "shown",
      answer: freshProviders,
      error: new ApiError("credentials_refused", "Cloudflare refused these credentials (401). Make new ones at https://dash.cloudflare.com/profile/api-tokens.", undefined, 400),
    }}
  />
</Story>

<Story name="As staff" asChild>
  <ProvidersView view={{ kind: "shown", answer: staffProviders }} {nav} />
</Story>
