<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import EmailView from "./EmailView.svelte";
  import { byHand, inPlace, installed, nothing, sending, staff, toSet } from "./fixtures.ts";
  import { ApiError } from "../../../../../api/call.ts";

  const { Story } = defineMeta({
    title: "Pages/Cloud Admin/Email",
    component: EmailView,
  });

  const nav: PageNav = {
    section: "Settings",
    label: "Settings pages",
    tabs: [
      { id: "service", label: "Service", href: "#service" },
      { id: "providers", label: "Providers", href: "#providers" },
      { id: "dns", label: "DNS records", href: "#dns" },
      { id: "email", label: "Email", href: "#email", current: true },
    ],
  };
</script>

<Story name="Loading" asChild>
  <EmailView view={{ kind: "loading" }} records={{ kind: "loading" }} {nav} />
</Story>

<Story name="Nothing sends mail yet" asChild>
  <EmailView view={{ kind: "shown", answer: nothing }} records={{ kind: "shown", answer: { ...byHand, domain: null, records: [], message: "Set the address mail is sent as first: its domain is the one these records are for." } }} {nav} />
</Story>

<Story name="The install's server in use" asChild>
  <EmailView view={{ kind: "shown", answer: installed }} records={{ kind: "loading" }} {nav} />
</Story>

<Story name="Choosing custom SMTP" asChild>
  <EmailView view={{ kind: "shown", answer: installed }} records={{ kind: "shown", answer: byHand }} choosing="smtp" {nav} />
</Story>

<Story name="Choosing an API sender" asChild>
  <EmailView view={{ kind: "shown", answer: installed }} records={{ kind: "shown", answer: byHand }} choosing="postmark" {nav} />
</Story>

<Story name="A provider in use with its sends" asChild>
  <EmailView view={{ kind: "shown", answer: sending, saved: "Postmark accepted these credentials." }} records={{ kind: "shown", answer: toSet }} {nav} />
</Story>

<Story name="A test that was refused" asChild>
  <EmailView
    view={{
      kind: "shown",
      answer: sending,
      tested: { ok: false, message: sending.sends[1]!.message!, send: sending.sends[1]! },
    }}
    records={{ kind: "shown", answer: inPlace }}
    {nav}
  />
</Story>

<Story name="The mail server refused the login" asChild>
  <EmailView
    view={{
      kind: "shown",
      answer: installed,
      error: new ApiError("mail_refused", "The mail server at smtp.example.com:587 refused the login (535 5.7.8 Authentication credentials invalid): check the username and password. Nothing was kept.", "/cloud/settings/email", 400),
    }}
    records={{ kind: "shown", answer: byHand }}
    choosing="smtp"
    {nav}
  />
</Story>

<Story name="Records set through the DNS provider" asChild>
  <EmailView view={{ kind: "shown", answer: sending }} records={{ kind: "shown", answer: inPlace, changed: ["CNAME pm-bounces.example.com pm.mtasv.net", "TXT _dmarc.example.com v=DMARC1; p=none"] }} {nav} />
</Story>

<Story name="As staff" asChild>
  <EmailView view={{ kind: "shown", answer: staff }} records={{ kind: "shown", answer: { ...toSet, can_set: false, records: toSet.records.map((record) => ({ ...record, settable: false })) } }} {nav} />
</Story>

<Story name="Refused" asChild>
  <EmailView view={{ kind: "refused", error: new ApiError("issuer_unavailable", "The hub could not answer just now; nothing was changed. Try again in a minute.", "/cloud/settings/email", 503) }} records={{ kind: "loading" }} {nav} />
</Story>
