<!-- /cloud/settings/updates: reads the updates through the generated client (UpdatesView), again every 15 seconds while the page is visible, and sends each change (the channel, holding updates, Update now, Roll back, Back up now) one at a time; each answers with the updates as they now stand. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { updatesAct, updatesGet, updatesSet, type UpdatesAnswer, type UpdatesSet } from "../../../../../api/generated/updates.ts";
  import { content } from "../../content.ts";
  import { updates as t } from "./content.ts";
  import { REREAD_EVERY_MS, whileVisible, type UpdatesActName, type UpdatesChange, type UpdatesState } from "./state.ts";
  import UpdatesView from "./UpdatesView.svelte";
  import { pageNav } from "../../../../page-nav.ts";

  let view = $state<UpdatesState>({ kind: "loading" });
  const nav = pageNav();
  /** Counts what has been sent, so a re-read that set out before a change never covers its answer. */
  let sent = 0;

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    sent += 1;
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(updatesGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  /** Reads again in place: what is shown stays until the answer comes, and a failure says how old it is. */
  async function reread() {
    if (view.kind !== "shown" || view.busy) return;
    const at = sent;
    try {
      const answer = await call(updatesGet, undefined);
      if (at === sent && view.kind === "shown" && !view.busy) view = { ...view, answer, stale: undefined };
    } catch (error) {
      if (at === sent && view.kind === "shown" && !view.busy) view = { ...view, stale: asApiError(error) };
    }
  }

  /** Sends one change, then shows the updates it answered with, or why it was refused. */
  async function change(what: UpdatesChange, run: () => Promise<UpdatesAnswer>) {
    if (view.kind !== "shown" || view.busy) return;
    sent += 1;
    const answer = view.answer;
    view = { kind: "shown", answer, busy: what };
    try {
      view = { kind: "shown", answer: await run(), done: what };
    } catch (error) {
      view = { kind: "shown", answer, error: { change: what, error: asApiError(error) } };
    }
  }

  const set = (wish: UpdatesSet, what: "channel" | "paused") => change(what, () => call(updatesSet, wish));
  const act = (what: UpdatesActName) => change(what, () => call(updatesAct, { act: what }));
  const retry = () => (view.kind === "shown" ? reread() : load());

  onMount(() => {
    void load();
    return whileVisible(() => void reread(), REREAD_EVERY_MS);
  });
</script>

<svelte:head>
  <title>{t.title} · {content.title}</title>
</svelte:head>

<UpdatesView {view} nav={nav()} onset={set} onact={act} onretry={retry} />
