<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { ApiError } from "../../../../api/call.ts";
  import ApprovalsView from "./ApprovalsView.svelte";
  import {
    afterDeployAlways,
    afterRestart,
    afterStop,
    deploy,
    full,
    migrate,
    nothing,
    nothingWaits,
    restart,
    restartChanged,
    tests,
    withLongStep,
  } from "./fixtures.ts";
  import { keyOf } from "./state.ts";

  const { Story } = defineMeta({ title: "Pages/Projects/Approvals", component: ApprovalsView });

  const shown = (answer: typeof full, changed: string[] = []) => ({ kind: "shown" as const, answer, changed });
</script>

<Story name="Three wait" args={{ view: shown(full) }} />
<Story name="From a notification: its card lit" args={{ view: shown(full), linked: keyOf(deploy) }} />
<Story name="From a link to one already answered" args={{ view: shown(afterRestart), linked: keyOf(restart) }} />
<Story name="A long exact step wraps" args={{ view: shown(withLongStep), linked: keyOf(migrate) }} />
<Story name="Changed since it was seen: shown first" args={{ view: shown(restartChanged, [keyOf(restart)]) }} />
<Story name="Approving" args={{ view: shown(full), busy: { key: keyOf(restart), choice: "approve" } }} />
<Story
  name="Approved: the card leaves"
  args={{
    view: shown(afterRestart),
    outcome: { kind: "decided", key: keyOf(restart), index: 0, project: restart.project, title: restart.title, choice: "approve" },
  }}
/>
<Story
  name="Denied"
  args={{
    view: shown(afterRestart),
    outcome: { kind: "decided", key: keyOf(restart), index: 0, project: restart.project, title: restart.title, choice: "deny" },
  }}
/>
<Story
  name="Approved always: it runs ahead of time now"
  args={{
    view: shown(afterDeployAlways),
    outcome: { kind: "decided", key: keyOf(deploy), index: 1, project: deploy.project, title: deploy.title, choice: "always" },
  }}
/>
<Story
  name="Refused: answered already"
  args={{
    view: shown(afterRestart),
    outcome: {
      kind: "not-decided",
      key: keyOf(restart),
      index: 0,
      title: restart.title,
      error: new ApiError("already_decided", "This request was already approved, 1 minute ago, from a phone.", undefined, 409),
    },
  }}
/>
<Story
  name="Refused: it still waits"
  args={{
    view: shown(full),
    outcome: {
      kind: "not-decided",
      key: keyOf(deploy),
      index: 1,
      title: deploy.title,
      error: new ApiError("cannot_always", "You set deploys to always ask you. Change that in your settings first.", undefined, 409),
    },
  }}
/>
<Story name="Stopping a step" args={{ view: shown(full), stopping: keyOf(tests) }} />
<Story
  name="Stopped"
  args={{ view: shown(afterStop), outcome: { kind: "stopped", project: tests.project, id: tests.id, what: tests.what } }}
/>
<Story
  name="Not stopped"
  args={{
    view: shown(full),
    outcome: {
      kind: "not-stopped",
      project: tests.project,
      id: tests.id,
      what: tests.what,
      error: new ApiError("issuer_unavailable", "The hub could not reach its store just now. Nothing changed; try again.", undefined, 503),
    },
  }}
/>
<Story name="Nothing waits" args={{ view: shown(nothing) }} />
<Story name="Nothing waits; steps run ahead of time" args={{ view: shown(nothingWaits) }} />
<Story
  name="Not up to date"
  args={{ view: { ...shown(full), stale: new ApiError("hub_unreachable", "TypeError: Failed to fetch", undefined, 0) } }}
/>
<Story name="Reading" args={{ view: { kind: "loading" } }} />
<Story
  name="Could not read"
  args={{ view: { kind: "refused", error: new ApiError("issuer_unavailable", "The hub could not reach its store just now. Nothing changed; try again.", undefined, 503) } }}
/>
<Story
  name="Signed out"
  args={{ view: { kind: "refused", error: new ApiError("sign_in_required", "Sign in to see what waits for you.", "/auth/login", 401) } }}
/>
