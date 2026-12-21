<!-- /agenticff/approvals: what waits for the person's yes or no, on every board, and what they approved ahead of time. Reads the hub (agenticff_approvals_list), then again every few seconds while the page is shown and at once when it comes back into view, so a request answered on the phone leaves this list too. Deciding (agenticff_approval_decide) and stopping a step approved ahead of time (agenticff_standing_revoke) each answer with the whole list, which replaces the one shown. Remembers each request as the person first saw it, so one that changed since is shown again first (state.ts). Reads the address's `#<project>-<id>` for the card a link points at (ApprovalsView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../api/call.ts";
  import {
    agenticffApprovalDecide,
    agenticffApprovalsList,
    agenticffStandingRevoke,
    type ApprovalView,
    type ApprovalsAnswer,
    type StandingView,
  } from "../../../../api/generated/agenticff.ts";
  import ApprovalsView from "./ApprovalsView.svelte";
  import { content } from "./content.ts";
  import { changedOf, keyOf, ordered, remember, reread, linkedOf, type ApprovalsState, type Choice, type Outcome, type Seen } from "./state.ts";

  /** How often the list is read again while it is shown. */
  const EVERY_MS = 5_000;

  let view = $state<ApprovalsState>({ kind: "loading" });
  let linked = $state<string | undefined>();
  let busy = $state<{ key: string; choice: Choice } | undefined>();
  let stopping = $state<string | undefined>();
  let outcome = $state<Outcome | undefined>();
  /** Each waiting request as the person first saw it. */
  let seen: Seen = {};
  /** Counts the writes begun, so a reading that started before one never draws over its answer. */
  let writes = 0;

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  function show(answer: ApprovalsAnswer) {
    seen = remember(seen, answer);
    view = { kind: "shown", answer, changed: changedOf(seen, answer) };
  }

  async function load() {
    const began = writes;
    try {
      const answer = await call(agenticffApprovalsList, undefined);
      if (began !== writes || busy || stopping) return;
      show(answer);
    } catch (error) {
      if (began !== writes) return;
      // A list already shown stays while one reading fails, and says so; the first reading shows why.
      view = view.kind === "shown" ? { ...view, stale: asApiError(error) } : { kind: "refused", error: asApiError(error) };
    }
  }

  async function decide(approval: ApprovalView, choice: Choice) {
    if (view.kind !== "shown" || busy) return;
    const key = keyOf(approval);
    const index = ordered(view.answer.waiting, view.changed).findIndex((each) => keyOf(each) === key);
    writes += 1;
    busy = { key, choice };
    outcome = undefined;
    try {
      const answer = await call(agenticffApprovalDecide, {
        project: approval.project,
        id: approval.id,
        approve: choice !== "deny",
        always: choice === "always",
        version: approval.version,
      });
      show(answer);
      outcome = { kind: "decided", key, index, project: approval.project, title: approval.title, choice };
      if (linked === key) linked = undefined;
    } catch (error) {
      outcome = { kind: "not-decided", key, index, title: approval.title, error: asApiError(error) };
      busy = undefined;
      // Answered somewhere else, or changed: what waits now is read again.
      await load();
    } finally {
      busy = undefined;
    }
  }

  async function stop(standing: StandingView) {
    if (stopping) return;
    writes += 1;
    stopping = keyOf(standing);
    outcome = undefined;
    const what = { project: standing.project, id: standing.id, what: standing.what };
    try {
      show(await call(agenticffStandingRevoke, { project: standing.project, id: standing.id }));
      outcome = { kind: "stopped", ...what };
    } catch (error) {
      outcome = { kind: "not-stopped", ...what, error: asApiError(error) };
      stopping = undefined;
      await load();
    } finally {
      stopping = undefined;
    }
  }

  function readAgain(key: string) {
    if (view.kind !== "shown") return;
    seen = reread(seen, view.answer, key);
    view = { ...view, changed: changedOf(seen, view.answer) };
  }

  async function retry() {
    view = { kind: "loading" };
    await load();
  }

  function page(path: string) {
    window.location.assign(path);
  }

  onMount(() => {
    const aim = () => (linked = linkedOf(window.location.hash));
    const back = () => {
      if (document.visibilityState === "visible" && view.kind === "shown" && !busy && !stopping) void load();
    };
    aim();
    void load();
    window.addEventListener("hashchange", aim);
    document.addEventListener("visibilitychange", back);
    const timer = window.setInterval(back, EVERY_MS);
    return () => {
      window.clearInterval(timer);
      window.removeEventListener("hashchange", aim);
      document.removeEventListener("visibilitychange", back);
    };
  });
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<ApprovalsView
  {view}
  {linked}
  {busy}
  {stopping}
  {outcome}
  ondecide={decide}
  onreread={readAgain}
  onstop={stop}
  onretry={retry}
  onpage={page}
/>
