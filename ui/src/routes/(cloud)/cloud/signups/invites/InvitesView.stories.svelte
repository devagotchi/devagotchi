<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import InvitesView from "./InvitesView.svelte";
  import { fixtures, readOnly } from "./fixtures.ts";
  import type { InviteChoice } from "./state.ts";

  const { Story } = defineMeta({ title: "Cloud Admin/Sign-ups/Invites", component: InvitesView });
  const made = {
    invite: fixtures.some.invites[0]!,
    code: fixtures.madeCode,
    link: `https://app.example.test/signup#invite=${fixtures.madeCode}`,
  };
  /** An invite to Grace on Pro, a plan that includes a friendly address. */
  const toGrace: Partial<InviteChoice> = { label: "Grace Hopper", email: "grace@example.com", plan: "pro" };
  const typed = (address: string): Partial<InviteChoice> => ({ ...toGrace, address, addressTyped: true });
  const forMany: Partial<InviteChoice> = { label: "Launch week", uses: "many", plan: "pro" };
  const onFree: Partial<InviteChoice> = { ...toGrace, plan: "free" };
</script>

<Story name="Loading" args={{ view: { kind: "loading" } }} />

<Story name="Refused" args={{ view: { kind: "refused", error: fixtures.store } }} />

<Story name="Empty" args={{ view: { kind: "shown", invites: fixtures.empty } }} />

<Story name="Some invites" args={{ view: { kind: "shown", invites: fixtures.some } }} />

<Story name="Just made" args={{ view: { kind: "shown", invites: fixtures.some, made } }} />

<Story name="Making" args={{ view: { kind: "shown", invites: fixtures.some, busy: "make" } }} />

<Story name="Refused change" args={{ view: { kind: "shown", invites: fixtures.some, error: fixtures.invalid } }} />

<Story name="Staff who only see" args={{ view: { kind: "shown", invites: readOnly } }} />

<Story name="Without mail" args={{ view: { kind: "shown", invites: fixtures.noMail } }} />

<Story name="Previewing" args={{ view: { kind: "shown", invites: fixtures.empty, busy: "preview" } }} />

<Story name="Preview of an invite to a person" args={{ view: { kind: "shown", invites: fixtures.empty, preview: fixtures.message } }} />

<Story name="Sent by email" args={{ view: { kind: "shown", invites: fixtures.some, made: fixtures.emailed } }} />

<Story name="Message to hand over" args={{ view: { kind: "shown", invites: fixtures.noMail, made: fixtures.handOver } }} />

<Story name="Email refused" args={{ view: { kind: "shown", invites: fixtures.some, made: fixtures.emailFailed } }} />

<Story name="Address proposed" args={{ view: { kind: "shown", invites: fixtures.empty }, start: toGrace, address: fixtures.address.proposed }} />

<Story name="Address changed by staff" args={{ view: { kind: "shown", invites: fixtures.empty }, start: typed("hopper-labs"), address: fixtures.address.changed }} />

<Story name="Address taken" args={{ view: { kind: "shown", invites: fixtures.empty }, start: typed("grace-hopper"), address: fixtures.address.taken }} />

<Story name="Address reserved" args={{ view: { kind: "shown", invites: fixtures.empty }, start: typed("support"), address: fixtures.address.reserved }} />

<Story name="Address not an address" args={{ view: { kind: "shown", invites: fixtures.empty }, start: typed("-grace"), address: fixtures.address.invalid }} />

<Story name="Address being checked" args={{ view: { kind: "shown", invites: fixtures.empty }, start: typed("grace-hopper") }} />

<Story name="Plan with a random address only" args={{ view: { kind: "shown", invites: fixtures.empty }, start: onFree }} />

<Story name="Code for many people" args={{ view: { kind: "shown", invites: fixtures.empty }, start: forMany }} />

<Story name="Hub without addresses" args={{ view: { kind: "shown", invites: fixtures.noAddresses }, start: toGrace }} />

<Story name="Address refused when made" args={{ view: { kind: "shown", invites: fixtures.empty, error: fixtures.addressTaken }, start: typed("grace-hopper"), address: fixtures.address.taken }} />
