<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import ProvidersView from "./ProvidersView.svelte";
  import { freshProviders, providersAnswer, staffProviders } from "./fixtures.ts";
  import { ApiError } from "../../../../../api/call.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/Providers",
    component: ProvidersView,
  });
</script>

<Story name="Loading" asChild>
  <ProvidersView view={{ kind: "loading" }} />
</Story>

<Story name="Nothing connected yet" asChild>
  <ProvidersView view={{ kind: "shown", answer: freshProviders }} />
</Story>

<Story name="Cloudflare in use" asChild>
  <ProvidersView view={{ kind: "shown", answer: providersAnswer, recorded: "Connected Cloudflare (Cloudflare), in use.", check: { ok: true, message: "Cloudflare accepted these credentials.", at: 1797000000 } }} />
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
  <ProvidersView view={{ kind: "shown", answer: staffProviders }} />
</Story>
