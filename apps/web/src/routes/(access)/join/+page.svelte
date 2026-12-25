<!-- /join: the welcome page of a customer the team added (POA&M 325). Their welcome link brings its token after `#`, which no request carries and which leaves the address bar at once; the page reads what the link gives (identity_welcome_check), takes their password (identity_welcome_set, which signs the browser in) and goes on to the page that asks their username and age. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import { identityWelcomeCheck, identityWelcomeSet } from "../../../api/generated/identity.ts";
  import JoinView from "./JoinView.svelte";
  import { content } from "./content.ts";
  import { refusedView, tokenOf, type JoinView as View } from "./state.ts";

  let view = $state<View>({ kind: "loading" });
  let saving = $state(false);
  let error = $state<ApiError | undefined>();
  let token = "";

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    if (!token) {
      view = { kind: "spent" };
      return;
    }
    view = { kind: "loading" };
    try {
      view = { kind: "ready", check: await call(identityWelcomeCheck, { token }) };
    } catch (refused) {
      view = refusedView(asApiError(refused));
    }
  }

  onMount(() => {
    token = tokenOf(window.location.hash);
    if (window.location.hash) history.replaceState(null, "", window.location.pathname);
    void load();
  });

  async function set(password: string) {
    saving = true;
    error = undefined;
    try {
      const done = await call(identityWelcomeSet, { token, password });
      view = { kind: "done", next: done.next };
      // Signed in now: the page the engine names finishes the account.
      window.location.assign(done.next);
    } catch (refused) {
      const said = asApiError(refused);
      if (said.code === "invalid_link") view = { kind: "spent" };
      else error = said;
    } finally {
      saving = false;
    }
  }
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<main class="page">
  <JoinView {view} {saving} {error} onset={set} onretry={load} />
</main>

<style>
  .page {
    min-block-size: 100%;
    background-color: var(--cl-color-bg-page);
  }
</style>
