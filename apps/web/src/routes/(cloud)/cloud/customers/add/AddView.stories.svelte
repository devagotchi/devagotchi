<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import AddView from "./AddView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Cloud/Customers/Add a customer", component: AddView, parameters: { layout: "fullscreen" } });

  const grace = { first: "Grace", last: "Hopper", email: "grace@example.com", plan: "pro" };
</script>

<Story name="Loading" args={{ view: { kind: "loading" } }} />
<Story name="Refused" args={{ view: { kind: "refused", error: fixtures.store } }} />
<Story name="Not permitted" args={{ view: { kind: "refused", error: fixtures.notPermitted } }} />
<Story name="The form" args={{ view: { kind: "shown", form: fixtures.form } }} />
<Story name="The form filled in" args={{ view: { kind: "shown", form: fixtures.form }, address: fixtures.free, start: { ...grace, address: "grace-hopper" } }} />
<Story name="An address taken" args={{ view: { kind: "shown", form: fixtures.form }, address: fixtures.taken, start: { ...grace, address: "grace-hopper", addressTyped: true } }} />
<Story name="A plan asking fewer names" args={{ view: { kind: "shown", form: fixtures.lean }, start: { plan: "pro" } }} />
<Story name="On a hub without mail or addresses" args={{ view: { kind: "shown", form: fixtures.plain }, start: grace }} />
<Story name="Adding" args={{ view: { kind: "shown", form: fixtures.form, busy: true }, start: grace }} />
<Story name="The email has an account" args={{ view: { kind: "shown", form: fixtures.form, error: fixtures.emailTaken }, start: grace }} />
<Story name="Added and emailed" args={{ view: { kind: "shown", form: fixtures.form, made: fixtures.made } }} />
<Story name="Added with a link to hand over" args={{ view: { kind: "shown", form: fixtures.plain, made: fixtures.handedOver } }} />
<Story name="Added but the email was refused" args={{ view: { kind: "shown", form: fixtures.form, made: fixtures.mailRefused } }} />
