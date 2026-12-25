<!-- /cloud/requests/expert: reads the site's Talk to an expert requests through the generated client, answers one (by email when asked) and closes one (RequestsView); each change answers with every request as it now stands and what was recorded. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { feedbackRequestAnswer, feedbackRequestClose, feedbackRequestsList, type RequestsChanged } from "../../../../../api/generated/feedback.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import RequestsView from "./RequestsView.svelte";
  import { content } from "./content.ts";
  import type { Draft, RequestsState } from "./state.ts";

  let view = $state<RequestsState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", requests: await call(feedbackRequestsList, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function settle(id: string, change: () => Promise<RequestsChanged>) {
    if (view.kind !== "shown" || view.busy) return;
    const requests = view.requests;
    view = { kind: "shown", requests, busy: id };
    try {
      const changed = await change();
      view = { kind: "shown", requests: changed.answer, recorded: changed.recorded };
    } catch (error) {
      view = { kind: "shown", requests, error: asApiError(error) };
    }
  }

  const answer = (id: string, draft: Draft) => settle(id, () => call(feedbackRequestAnswer, { id, reply: draft.reply, mail: draft.mail }));
  const close = (id: string) => settle(id, () => call(feedbackRequestClose, { id }));

  onMount(load);
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<RequestsView {view} nav={nav()} onanswer={answer} onclose={close} onretry={load} />
