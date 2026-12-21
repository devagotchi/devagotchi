<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import DnsView from "./DnsView.svelte";
  import {
    NOW,
    allRight,
    appElsewhere,
    byHand,
    byHandOnly,
    fixedAll,
    fixedLeft,
    freshZone,
    noAddress,
    noNames,
    noProvider,
    noZone,
    pending,
    staffSees,
    tokenRefused,
    unreachable,
  } from "./fixtures.ts";
  import { ApiError } from "../../../../../api/call.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/DNS",
    component: DnsView,
  });

  const here = "/cloud/settings/dns";
</script>

<Story name="Loading" asChild>
  <DnsView view={{ kind: "loading" }} />
</Story>

<Story name="Every address right" asChild>
  <DnsView view={{ kind: "shown", answer: allRight, at: NOW }} />
</Story>

<Story name="Addresses need a change" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW }} />
</Story>

<Story name="The app points at another server" asChild>
  <DnsView view={{ kind: "shown", answer: appElsewhere, at: NOW }} />
</Story>

<Story name="A new zone with IPv6" asChild>
  <DnsView view={{ kind: "shown", answer: freshZone, at: NOW }} />
</Story>

<Story name="Waiting for the nameservers" asChild>
  <DnsView view={{ kind: "shown", answer: pending, at: NOW }} />
</Story>

<Story name="Fix all confirmation" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW }} confirming="all" />
</Story>

<Story name="Fix one address confirmation" asChild>
  <DnsView view={{ kind: "shown", answer: appElsewhere, at: NOW }} confirming="app.example.com" />
</Story>

<Story name="Fixing" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW, busy: "fix" }} />
</Story>

<Story name="Fixed every address" asChild>
  <DnsView view={{ kind: "shown", answer: fixedAll.answer, at: NOW, fixed: fixedAll }} />
</Story>

<Story name="Fixed with addresses left" asChild>
  <DnsView view={{ kind: "shown", answer: fixedLeft.answer, at: NOW, fixed: fixedLeft }} />
</Story>

<Story name="Fix refused part way" asChild>
  <DnsView
    view={{
      kind: "shown",
      answer: byHand,
      at: NOW,
      error: new ApiError(
        "dns_failed",
        "Made 1 change (www.example.com: create A 203.0.113.7). At app.example.com, delete CNAME preview.example.net (proxied) was not done: Cloudflare answered 503 Service Unavailable. Nothing after it was changed.",
        here,
        502,
      ),
    }}
  />
</Story>

<Story name="Checking again" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW, busy: "check" }} />
</Story>

<Story name="Could not read again" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW, stale: new ApiError("hub_unreachable", "The service did not answer.", undefined, 0) }} />
</Story>

<Story name="As staff" asChild>
  <DnsView view={{ kind: "shown", answer: staffSees, at: NOW }} />
</Story>

<Story name="No DNS provider" asChild>
  <DnsView view={{ kind: "shown", answer: noProvider, at: NOW }} />
</Story>

<Story name="No zone for the domain" asChild>
  <DnsView view={{ kind: "shown", answer: noZone, at: NOW }} />
</Story>

<Story name="Token refused" asChild>
  <DnsView view={{ kind: "shown", answer: tokenRefused, at: NOW }} />
</Story>

<Story name="Provider unreachable" asChild>
  <DnsView view={{ kind: "shown", answer: unreachable, at: NOW }} />
</Story>

<Story name="Set by hand" asChild>
  <DnsView view={{ kind: "shown", answer: byHandOnly, at: NOW }} />
</Story>

<Story name="Server address not set" asChild>
  <DnsView view={{ kind: "shown", answer: noAddress, at: NOW }} />
</Story>

<Story name="No domain" asChild>
  <DnsView view={{ kind: "shown", answer: noNames, at: NOW }} />
</Story>

<Story name="Could not be read" asChild>
  <DnsView
    view={{
      kind: "refused",
      error: new ApiError("sign_in_required", "Sign in as someone who runs this hub to see its DNS.", "/auth/login?return_to=%2Fcloud%2Fsettings%2Fdns", 401),
    }}
  />
</Story>
