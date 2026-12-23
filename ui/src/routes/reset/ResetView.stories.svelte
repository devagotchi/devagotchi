<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import ResetView from "./ResetView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Reset", component: ResetView, parameters: { layout: "fullscreen" } });
</script>

<Story name="Loading" args={{ view: { kind: "loading" } }} />
<Story name="Refused" args={{ view: { kind: "refused", error: fixtures.store } }} />
<Story name="Ask for a link" args={{ view: { kind: "ask", answer: fixtures.mail } }} />
<Story name="No mail on this hub" args={{ view: { kind: "ask", answer: fixtures.noMail } }} />
<Story name="Asked" args={{ view: { kind: "asked", minutes: 30 } }} />
<Story name="Choose the new password" args={{ view: { kind: "set", answer: fixtures.mail, token: fixtures.token } }} />
<Story name="A weak new password" args={{ view: { kind: "set", answer: fixtures.mail, token: fixtures.token }, error: fixtures.weak }} />
<Story name="A spent link" args={{ view: { kind: "set", answer: fixtures.mail, token: fixtures.token }, error: fixtures.invalid }} />
<Story name="Done" args={{ view: { kind: "done", next: "/auth/login" } }} />
