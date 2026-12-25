<!-- /machines/add: adds the person's machine through the generated client, then asks where it is, less often each time, until it is online or its line's time is up (AddMachineView). -->
<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { NO_KNOWLEDGE, loadKnowledge } from "../../../../api/knowledge.ts";
  import { ApiError, CALL_REFUSALS, call } from "../../../../api/call.ts";
  import { machinesAdd, machinesReadyGet } from "../../../../api/generated/machines.ts";
  import AddMachineView, { type AddState, type Adding } from "./AddMachineView.svelte";
  import { content, type System } from "./content.ts";
  import { pacing, slower } from "./pacing.ts";
  import { pageNav } from "../../../page-nav.ts";

  let view = $state<AddState>({ kind: "choose" });
  const nav = pageNav();
  let knowledge = $state(NO_KNOWLEDGE);

  onMount(() => {
    void loadKnowledge().then((loaded) => (knowledge = loaded));
  });
  let timer: ReturnType<typeof setTimeout> | undefined;
  /** When the screen stops waiting, in milliseconds since the epoch. */
  let deadline = 0;
  /** How long the line's code lasts: the screen waits that long again once the machine joined. */
  let span = 0;
  let joined = false;
  /** The screen was left: an answer still on its way schedules nothing. */
  let left = false;

  const asApiError = (error: unknown) =>
    error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0);

  function stop() {
    if (timer !== undefined) clearTimeout(timer);
    timer = undefined;
  }

  async function add(name: string, system: System) {
    stop();
    view = { kind: "choose", adding: true };
    try {
      const added = await call(machinesAdd, { name });
      // The line's own time, and the same span again once the machine has joined.
      deadline = added.expires_at * 1000;
      span = Math.max(0, deadline - Date.now());
      joined = false;
      view = { kind: "waiting", system, added };
      timer = setTimeout(() => ask({ system, added }, pacing.firstMs), pacing.firstMs);
    } catch (error) {
      const refused = asApiError(error);
      view = refused.status === 401 ? { kind: "refused", error: refused } : { kind: "choose", error: refused };
    }
  }

  async function ask(adding: Adding, waitedMs: number) {
    let wait = slower(waitedMs);
    try {
      const ready = await call(machinesReadyGet, { name: adding.added.name });
      const moved = ready.state !== adding.ready?.state;
      if (!joined && ready.state !== "not_enrolled") {
        joined = true;
        deadline = Math.max(deadline, Date.now() + span);
      }
      const next = { ...adding, ready };
      if (ready.state === "online") {
        view = { kind: "online", ...next, ready };
        return;
      }
      if (ready.state === "revoked") {
        view = { kind: "timed_out", ...next };
        return;
      }
      view = { kind: "waiting", ...next };
      if (moved) wait = pacing.firstMs;
      adding = next;
    } catch (error) {
      const refused = asApiError(error);
      if (refused.code !== CALL_REFUSALS.unreachable) {
        view = { kind: "refused", error: refused };
        return;
      }
      view = { kind: "waiting", ...adding, unreachable: true };
    }
    if (left) return;
    if (Date.now() >= deadline) {
      view = { kind: "timed_out", ...adding };
      return;
    }
    const current = adding;
    timer = setTimeout(() => ask(current, wait), wait);
  }

  function restart() {
    stop();
    view = { kind: "choose" };
  }

  // A refusal's `next` is a page of the hub's own (its sign-in, the account), not one of this
  // app's routes: the browser goes there itself.
  function next(path: string) {
    window.location.assign(path);
  }

  onDestroy(() => {
    left = true;
    stop();
  });
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<AddMachineView {view} nav={nav()} {knowledge} onadd={add} onrestart={restart} onnext={next} />
