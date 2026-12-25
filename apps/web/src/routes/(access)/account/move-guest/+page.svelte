<!-- /account/move-guest: reads what would move through the generated client, and moves it on confirm (MoveGuestView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../api/call.ts";
  import {
    identityMoveGuestConfirm,
    identityMoveGuestPreview,
    type ClashAnswer,
  } from "../../../../api/generated/identity.ts";
  import MoveGuestView, { type MoveGuestState } from "./MoveGuestView.svelte";
  import { content } from "./content.ts";

  let view = $state<MoveGuestState>({ kind: "loading" });

  const asApiError = (error: unknown) =>
    error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0);

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "preview", preview: await call(identityMoveGuestPreview, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function confirm(choices: ClashAnswer[]) {
    if (view.kind !== "preview" || view.confirming) return;
    const preview = view.preview;
    view = { kind: "preview", preview, confirming: true };
    try {
      view = { kind: "done", receipt: await call(identityMoveGuestConfirm, { choices }) };
    } catch (error) {
      view = { kind: "preview", preview, error: asApiError(error) };
    }
  }

  // A refusal's `next` is a page of the hub's own (the account page, its sign-in), not one of
  // this app's routes: the browser goes there itself.
  function next(path: string) {
    window.location.assign(path);
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<MoveGuestView {view} onconfirm={confirm} onretry={load} onnext={next} />
