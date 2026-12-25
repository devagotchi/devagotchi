<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import WelcomeView from "./WelcomeView.svelte";
  import { ApiError } from "../../../api/call.ts";
  import { claimed, filled, free, nameless, staff, taken } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Welcome", component: WelcomeView });
</script>

<Story name="Straight after the claim" args={{ view: { kind: "shown", profile: claimed }, check: free }} />
<Story name="A username that is taken" args={{ view: { kind: "shown", profile: claimed }, check: taken }} />
<Story name="Filled from Google" args={{ view: { kind: "shown", profile: filled }, check: free }} />
<Story name="Reading" args={{ view: { kind: "loading" } }} />
<Story name="Staff asked no age" args={{ view: { kind: "shown", profile: staff }, check: free }} />
<Story name="A plan asked no names" args={{ view: { kind: "shown", profile: nameless }, check: free }} />
<Story
  name="Under the age"
  args={{
    view: { kind: "shown", profile: filled },
    check: free,
    saveError: new ApiError("too_young", "You need to be 16 or older to make an account here. Nothing was saved.", "/welcome", 400),
  }}
/>
