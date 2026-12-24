<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import InvitesView from "./InvitesView.svelte";
  import { fixtures, readOnly } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Cloud Admin/Sign-ups/Invites", component: InvitesView });
  const made = {
    invite: fixtures.some.invites[0]!,
    code: fixtures.madeCode,
    link: `https://app.example.test/signup#invite=${fixtures.madeCode}`,
  };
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
