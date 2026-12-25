<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import SignUpView from "./SignUpView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Sign up",
    component: SignUpView,
    parameters: { layout: "fullscreen" },
  });
</script>

<Story name="Loading" args={{ view: { kind: "loading" } }} />

<Story name="Refused" args={{ view: { kind: "refused", error: fixtures.store } }} />

<Story name="Open" args={{ view: { kind: "form", answer: fixtures.open, invite: "" } }} />

<Story name="Early access" args={{ view: { kind: "form", answer: fixtures.earlyAccess, invite: "" } }} />

<Story name="Closed without an invite" args={{ view: { kind: "form", answer: fixtures.closed, invite: "" } }} />

<Story name="Closed with a live invite" args={{ view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.live } }} />

<Story name="An invite that does not work" args={{ view: { kind: "form", answer: fixtures.closed, invite: "0000-0000-0000-0000", check: fixtures.dead } }} />

<Story name="Too young" args={{ view: { kind: "form", answer: fixtures.open, invite: "" }, error: fixtures.tooYoung }} />

<Story name="Email taken" args={{ view: { kind: "form", answer: fixtures.open, invite: "" }, error: fixtures.taken }} />

<Story name="Saving" args={{ view: { kind: "form", answer: fixtures.open, invite: "" }, saving: true }} />

<Story name="Made and waiting" args={{ view: { kind: "made", waiting: true, next: "/" } }} />

<Story name="Made" args={{ view: { kind: "made", waiting: false, next: "/" } }} />

<Story name="Nobody signs up here" args={{ view: { kind: "none", answer: fixtures.none } }} />

<Story name="An invite to a person" args={{ view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.toGrace } }} />

<Story name="An invite for your own account" args={{ view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: { ...fixtures.toGrace, account: true, yours: true } } }} />

<Story name="An invite for an account to sign in to" args={{ view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: { ...fixtures.toGrace, account: true, yours: false } } }} />

<Story name="Accepting" args={{ view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: { ...fixtures.toGrace, account: true, yours: true } }, saving: true }} />

<Story name="An invite sent to another address" args={{ view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.toGrace }, error: fixtures.forAnother }} />

<Story name="An invite with a friendly address" args={{ view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.withAddress } }} />

<Story name="An invite whose address was taken" args={{ view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.addressGone } }} />

<Story name="Asking fewer fields" args={{ view: { kind: "form", answer: fixtures.lean, invite: "" } }} />

<Story name="An invite to a plan asked no age" args={{ view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.noAge } }} />

<Story name="Made at its friendly address"args={{ view: { kind: "made", waiting: false, next: "/", address: fixtures.given } }} />

<Story name="Made with its address taken meanwhile" args={{ view: { kind: "made", waiting: false, next: "/", address: fixtures.kept } }} />
