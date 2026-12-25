<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import DeployView from "./DeployView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Views/Deploy",
    component: DeployView,
    parameters: { layout: "fullscreen" },
    args: { now: fixtures.at },
  });

  const ready = (run: (typeof fixtures)["asking"]) => ({ kind: "ready" as const, run, live: true });
</script>

<Story name="Loading" args={{ view: { kind: "loading" } }} />

<Story name="Waiting for the chat" args={{ view: { kind: "waiting" } }} />

<Story name="Link used" args={{ view: { kind: "lost", message: "This page's link was already used, or it expired." } }} />

<Story name="Asking the questions" args={{ view: ready(fixtures.asking) }} />

<Story name="Answers to confirm" args={{ view: ready(fixtures.confirming) }} />

<Story name="The plan to approve" args={{ view: ready(fixtures.planning) }} />

<Story name="Install shown first" args={{ view: ready(fixtures.approving) }} />

<Story name="Install running" args={{ view: ready(fixtures.running) }} />

<Story name="Reconnecting" args={{ view: { kind: "ready", run: fixtures.running, live: false } }} />

<Story name="A step failed" args={{ view: ready(fixtures.failed) }} />

<Story name="The operators step with its links" args={{ view: ready(fixtures.operator) }} />

<Story name="Claim link ready" args={{ view: ready(fixtures.claimable) }} />

<Story name="Paused" args={{ view: ready(fixtures.paused) }} />

<Story name="Refused" args={{ view: ready(fixtures.confirming), refused: fixtures.refused }} />

<Story name="Finished" args={{ view: ready(fixtures.finished) }} />

<Story name="In a chat" args={{ view: ready(fixtures.claimable), place: "chat" }} />

<Story name="The servers password to type" args={{ view: ready(fixtures.password) }} />

<Story name="The servers password saved" args={{ view: ready(fixtures.passwordSaved) }} />

<Story name="The password asked in a chat" args={{ view: ready(fixtures.password), place: "chat" }} />

<Story name="A secret the AI asked for" args={{ view: ready(fixtures.asked) }} />
