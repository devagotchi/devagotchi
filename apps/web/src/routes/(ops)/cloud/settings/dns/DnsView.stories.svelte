<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import DnsView from "./DnsView.svelte";
  import {
    NOW,
    allRight,
    appElsewhere,
    byHand,
    byHandOnly,
    domainByHand,
    domainConnect,
    domainElsewhere,
    domainMove,
    domainReady,
    domainRegister,
    fixedAll,
    fixedLeft,
    fixingSoFar,
    freshZone,
    hostedSpaces,
    noAddress,
    noNames,
    noProvider,
    noZone,
    pending,
    refusedSteps,
    staffSees,
    tokenRefused,
    unreachable,
  } from "./fixtures.ts";
  import { ApiError } from "../../../../../api/call.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/DNS",
    component: DnsView,
  });

  const nav: PageNav = {
    section: "Settings",
    label: "Settings pages",
    tabs: [
      { id: "service", label: "Service", href: "#service" },
      { id: "providers", label: "Providers", href: "#providers" },
      { id: "dns", label: "DNS records", href: "#dns", current: true },
      { id: "updates", label: "Updates", href: "#updates" },
      { id: "sign-in", label: "Sign-in", href: "#sign-in" },
      { id: "email", label: "Email", href: "#email" },
    ],
  };

  const here = "/cloud/settings/dns";
</script>

<Story name="Loading" asChild>
  <DnsView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="Every address right" asChild>
  <DnsView view={{ kind: "shown", answer: allRight, at: NOW }} {nav} />
</Story>

<Story name="A hosted service: one record for every customer's address" asChild>
  <DnsView view={{ kind: "shown", answer: hostedSpaces, at: NOW }} {nav} />
</Story>

<Story name="Addresses need a change" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW }} {nav} />
</Story>

<Story name="The app points at another server" asChild>
  <DnsView view={{ kind: "shown", answer: appElsewhere, at: NOW }} {nav} />
</Story>

<Story name="A new zone with IPv6" asChild>
  <DnsView view={{ kind: "shown", answer: freshZone, at: NOW }} {nav} />
</Story>

<Story name="Waiting for the nameservers" asChild>
  <DnsView view={{ kind: "shown", answer: pending, at: NOW }} {nav} />
</Story>

<Story name="Fix all confirmation" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW }} confirming="all" {nav} />
</Story>

<Story name="Fix one address confirmation" asChild>
  <DnsView view={{ kind: "shown", answer: appElsewhere, at: NOW }} confirming="app.example.com" {nav} />
</Story>

<Story name="Fixing" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW, busy: "fix", steps: [] }} {nav} />
</Story>

<Story name="Fixing step by step" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW, busy: "fix", steps: fixingSoFar }} {nav} />
</Story>

<Story name="Fixed every address" asChild>
  <DnsView view={{ kind: "shown", answer: fixedAll.answer, at: NOW, fixed: fixedAll, steps: fixedAll.steps }} {nav} />
</Story>

<Story name="Fixed with addresses left" asChild>
  <DnsView view={{ kind: "shown", answer: fixedLeft.answer, at: NOW, fixed: fixedLeft, steps: fixedLeft.steps }} {nav} />
</Story>

<Story name="Fix refused part way" asChild>
  <DnsView
    view={{
      kind: "shown",
      answer: byHand,
      at: NOW,
      steps: refusedSteps,
      error: new ApiError(
        "dns_failed",
        "Made 1 change (www.example.com: create A 203.0.113.7). At auth.example.com, update A 198.51.100.4 to A 203.0.113.7 was not done: Cloudflare answered 400 Bad Request: 1004 DNS Validation Error. Nothing after it was changed.",
        here,
        502,
      ),
    }}
  />
</Story>

<Story name="Checking again" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW, busy: "check" }} {nav} />
</Story>

<Story name="Could not read again" asChild>
  <DnsView view={{ kind: "shown", answer: byHand, at: NOW, stale: new ApiError("hub_unreachable", "The service did not answer.", undefined, 0) }} {nav} />
</Story>

<Story name="As staff" asChild>
  <DnsView view={{ kind: "shown", answer: staffSees, at: NOW }} {nav} />
</Story>

<Story name="No DNS provider" asChild>
  <DnsView view={{ kind: "shown", answer: noProvider, at: NOW }} {nav} />
</Story>

<Story name="No zone for the domain" asChild>
  <DnsView view={{ kind: "shown", answer: noZone, at: NOW }} {nav} />
</Story>

<Story name="Token refused" asChild>
  <DnsView view={{ kind: "shown", answer: tokenRefused, at: NOW }} {nav} />
</Story>

<Story name="Provider unreachable" asChild>
  <DnsView view={{ kind: "shown", answer: unreachable, at: NOW }} {nav} />
</Story>

<Story name="Set by hand" asChild>
  <DnsView view={{ kind: "shown", answer: byHandOnly, at: NOW }} {nav} />
</Story>

<Story name="Server address not set" asChild>
  <DnsView view={{ kind: "shown", answer: noAddress, at: NOW }} {nav} />
</Story>

<Story name="No domain" asChild>
  <DnsView view={{ kind: "shown", answer: noNames, at: NOW }} {nav} />
</Story>

<Story name="Could not be read" asChild>
  <DnsView
    view={{
      kind: "refused",
      error: new ApiError("sign_in_required", "Sign in as someone who runs this hub to see its DNS.", "/auth/login?return_to=%2Fcloud%2Fsettings%2Fdns", 401),
    }}
  />
</Story>

<Story name="Your domain on its DNS host to connect" asChild>
  <DnsView view={{ kind: "shown", answer: noProvider, at: NOW }} domain={{ kind: "shown", answer: domainConnect }} {nav} />
</Story>

<Story name="Your domain connected" asChild>
  <DnsView view={{ kind: "shown", answer: allRight, at: NOW }} domain={{ kind: "shown", answer: domainReady }} {nav} />
</Story>

<Story name="Your domain must move its nameservers" asChild>
  <DnsView view={{ kind: "shown", answer: noProvider, at: NOW }} domain={{ kind: "shown", answer: domainMove }} {nav} />
</Story>

<Story name="Your domain set by hand for now" asChild>
  <DnsView view={{ kind: "shown", answer: byHandOnly, at: NOW }} domain={{ kind: "shown", answer: domainByHand }} {nav} />
</Story>

<Story name="Your domain answered elsewhere" asChild>
  <DnsView view={{ kind: "shown", answer: noZone, at: NOW }} domain={{ kind: "shown", answer: domainElsewhere }} {nav} />
</Story>

<Story name="Your domain not registered" asChild>
  <DnsView view={{ kind: "shown", answer: noProvider, at: NOW }} domain={{ kind: "shown", answer: domainRegister }} {nav} />
</Story>

<Story name="Your domain being read" asChild>
  <DnsView view={{ kind: "shown", answer: allRight, at: NOW }} domain={{ kind: "loading" }} {nav} />
</Story>

<Story name="Your domain could not be read" asChild>
  <DnsView
    view={{ kind: "shown", answer: allRight, at: NOW }}
    domain={{ kind: "refused", error: new ApiError("issuer_unavailable", "The hub could not reach its store. Try again in a minute.", here, 503) }}
    {nav}
  />
</Story>
