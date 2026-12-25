<!-- /signup: making an account on a hosted hub (ADR 0020). The rule now (identity_sign_up_get); an invite code from the link's fragment, which no request carries and which leaves the address bar at once, or typed, checked as it is given (identity_invite_check: what it gives, and whether its address has an account here); then the account (identity_sign_up), which signs the browser in and sends it on: to where an AI app's way back goes (`?return_to=`), else the hub's root. An invite to an address that has an account is taken into it (identity_invite_accept) by that account, signed in. When the invite proposed a friendly address (POA&M 322), the page stays to say where the space answers, and goes on by its link. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import { identityInviteAccept, identityInviteCheck, identitySignUp, identitySignUpGet } from "../../../api/generated/identity.ts";
  import SignUpView from "./SignUpView.svelte";
  import { content } from "./content.ts";
  import { fieldsOf, inviteOf, personOf, returnOf, type PersonChoice, type SignUpView as View } from "./state.ts";

  let view = $state<View>({ kind: "loading" });
  let saving = $state(false);
  let checking = $state(false);
  let error = $state<ApiError | undefined>();
  let invite = "";

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      const answer = await call(identitySignUpGet, undefined);
      view = answer.mode === "none" ? { kind: "none", answer } : { kind: "form", answer, invite };
      if (invite && answer.mode !== "none") await check(invite);
    } catch (refused) {
      view = { kind: "refused", error: asApiError(refused) };
    }
  }

  onMount(() => {
    invite = inviteOf(window.location.hash);
    if (window.location.hash) history.replaceState(null, "", window.location.pathname + window.location.search);
    void load();
  });

  async function check(code: string) {
    if (view.kind !== "form") return;
    checking = true;
    try {
      const found = await call(identityInviteCheck, { code });
      if (view.kind === "form") view = { ...view, check: found };
    } catch (refused) {
      error = asApiError(refused);
    } finally {
      checking = false;
    }
  }

  async function signUp(person: PersonChoice, code: string) {
    if (view.kind !== "form") return;
    saving = true;
    error = undefined;
    try {
      const made = await call(identitySignUp, {
        person: personOf(person, fieldsOf(view)),
        invite: code || null,
        return_to: returnOf(window.location.search),
      });
      view = { kind: "made", waiting: made.waiting, next: made.next, address: made.address };
      // A friendly address its invite proposed is said before going on: given, or why not.
      if (!made.waiting && !made.address) window.location.assign(made.next);
    } catch (refused) {
      error = asApiError(refused);
    } finally {
      saving = false;
    }
  }

  async function accept(code: string) {
    saving = true;
    error = undefined;
    try {
      const taken = await call(identityInviteAccept, { code });
      view = { kind: "made", waiting: false, next: taken.next, address: taken.address };
      if (!taken.address) window.location.assign(taken.next);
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
  <SignUpView {view} {saving} {checking} {error} oncheck={check} onsignup={signUp} onaccept={accept} onretry={load} />
</main>

<style>
  /* The page on the spring ground the app's pages stand on, its form a comfortable width. */
  .page {
    min-block-size: 100%;
    background-color: var(--cl-color-bg-page);
    background-image:
      radial-gradient(60% 46% at 0% 0%, var(--cl-color-effect-wash-spring), transparent),
      radial-gradient(46% 40% at 100% 0%, var(--cl-color-effect-wash-mint), transparent);
  }
</style>
