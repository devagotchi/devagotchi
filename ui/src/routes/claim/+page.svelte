<!-- /claim: claiming a new hub (ADR 0020). The code comes in the link's fragment, which no request carries, and leaves the address bar at once (or a fresh link is emailed to the install's owner address, identity_claim_mail); the engine says where the claim stands (identity_claim_get), takes the code and the built-in password (identity_claim, which signs the browser in as the built-in account), then the master account (identity_master_make, which signs it in as the person), and the hub's root sends them on. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../api/call.ts";
  import { identityClaim, identityClaimGet, identityClaimMail, identityMasterMake, type AgeAnswer } from "../../api/generated/identity.ts";
  import ClaimView from "./ClaimView.svelte";
  import { content } from "./content.ts";
  import { codeOf, viewOf, type ClaimView as View, type MailAsk, type PersonChoice } from "./state.ts";

  let view = $state<View>({ kind: "loading" });
  let mail = $state<MailAsk>({ kind: "idle" });
  let saving = $state(false);
  let error = $state<ApiError | undefined>();
  let code = "";

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = viewOf(await call(identityClaimGet, undefined), code);
    } catch (refused) {
      view = { kind: "refused", error: asApiError(refused) };
    }
  }

  onMount(() => {
    code = codeOf(window.location.hash);
    // The code is the person's: it leaves the address bar (and the history) at once.
    if (window.location.hash) history.replaceState(null, "", window.location.pathname + window.location.search);
    void load();
  });

  async function claim(typed: string, password: string) {
    saving = true;
    error = undefined;
    try {
      view = viewOf(await call(identityClaim, { code: typed, password }), "");
    } catch (refused) {
      error = asApiError(refused);
    } finally {
      saving = false;
    }
  }

  // A fresh claim link by email: the engine sends it only to the install's owner address.
  async function mailLink() {
    mail = { kind: "sending" };
    try {
      const sent = await call(identityClaimMail, undefined);
      mail = { kind: "sent", minutes: sent.minutes };
    } catch (refused) {
      mail = { kind: "refused", error: asApiError(refused) };
    }
  }

  async function master(person: PersonChoice) {
    saving = true;
    error = undefined;
    try {
      const made = await call(identityMasterMake, { ...person, age: person.age as AgeAnswer });
      view = { kind: "made", next: made.next };
      window.location.assign(made.next);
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
  <ClaimView {view} {saving} {error} {mail} onclaim={claim} onmaster={master} onmail={mailLink} onretry={load} />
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
