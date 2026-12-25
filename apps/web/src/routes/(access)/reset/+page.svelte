<!-- /reset: password reset by email. Without a token, the address or username (identity_password_reset_ask, answered the same whether or not it has an account); the link the email carries brings its token after `#`, which no request carries and which leaves the address bar at once, for the new password (identity_password_reset, which ends every session). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import { identityPasswordReset, identityPasswordResetAsk, identityPasswordResetGet } from "../../../api/generated/identity.ts";
  import ResetView from "./ResetView.svelte";
  import { content } from "./content.ts";
  import { tokenOf, viewOf, type ResetView as View } from "./state.ts";

  let view = $state<View>({ kind: "loading" });
  let saving = $state(false);
  let error = $state<ApiError | undefined>();
  let token = "";

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = viewOf(await call(identityPasswordResetGet, undefined), token);
    } catch (refused) {
      view = { kind: "refused", error: asApiError(refused) };
    }
  }

  onMount(() => {
    token = tokenOf(window.location.hash);
    if (window.location.hash) history.replaceState(null, "", window.location.pathname);
    void load();
  });

  async function ask(login: string) {
    saving = true;
    error = undefined;
    try {
      const asked = await call(identityPasswordResetAsk, { login });
      view = { kind: "asked", minutes: asked.minutes };
    } catch (refused) {
      error = asApiError(refused);
    } finally {
      saving = false;
    }
  }

  async function set(password: string) {
    saving = true;
    error = undefined;
    try {
      const done = await call(identityPasswordReset, { token, password });
      view = { kind: "done", next: done.next };
    } catch (refused) {
      error = asApiError(refused);
    } finally {
      saving = false;
    }
  }
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<main class="page">
  <ResetView {view} {saving} {error} onask={ask} onset={set} onretry={load} />
</main>

<style>
  .page {
    min-block-size: 100%;
    background-color: var(--cl-color-bg-page);
  }
</style>
