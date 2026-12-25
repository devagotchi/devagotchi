<!-- /asks: what waits for the person, read from the engine (asks_list), with their phone notifications (notify_push_get) while `notify.push` is on for them, and read again every few seconds, so an ask answered anywhere else leaves this list too; a machine joining is approved here with its code (machines_approve). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import { asksList } from "../../../api/generated/input.ts";
  import { machinesApprove } from "../../../api/generated/machines.ts";
  import { notifyPushGet } from "../../../api/generated/notify.ts";
  import { access, on } from "../../access.svelte.ts";
  import AsksView from "./AsksView.svelte";
  import type { AsksState } from "./state.ts";

  let view = $state<AsksState>({ kind: "loading" });
  /** The one answer (the root layout's): whether phone notifications are on for this person. */
  const one = access();
  let busy = $state(false);
  let error = $state<ApiError | undefined>();

  const asApiError = (failure: unknown) => (failure instanceof ApiError ? failure : new ApiError("ui_error", String(failure), undefined, 0));

  async function load() {
    try {
      // Phone notifications only while their release flag is on for this person (the one answer).
      const push = on(one?.answer, "notify.push") ? call(notifyPushGet, undefined).catch(() => undefined) : Promise.resolve(undefined);
      const [asks, pushed] = await Promise.all([call(asksList, undefined), push]);
      view = { kind: "shown", answer: asks, push: pushed };
    } catch (failure) {
      if (view.kind !== "shown") view = { kind: "refused", error: asApiError(failure) };
    }
  }

  async function code(typed: string) {
    busy = true;
    error = undefined;
    try {
      await call(machinesApprove, { code: typed });
      await load();
    } catch (failure) {
      error = asApiError(failure);
    } finally {
      busy = false;
    }
  }

  onMount(() => {
    void load();
    const every = setInterval(() => void load(), 5000);
    return () => clearInterval(every);
  });
</script>

<AsksView {view} {busy} {error} oncode={code} onpage={(path) => window.location.assign(path)} />
