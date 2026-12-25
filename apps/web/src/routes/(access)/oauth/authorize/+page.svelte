<!-- /oauth/authorize: the approval screen. The hub serves it once the request checked out and the person is signed in (or Connect makes their account); it reads what to show for this same request through the generated client, and the browser posts its form (ApproveView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../api/call.ts";
  import { identityConsentGet, type AuthorizeQuery } from "../../../../api/generated/identity.ts";
  import ApproveView, { type ApproveState } from "./ApproveView.svelte";
  import { content } from "./content.ts";

  let view = $state<ApproveState>({ kind: "loading" });

  const FIELDS = [
    "response_type",
    "client_id",
    "redirect_uri",
    "code_challenge",
    "code_challenge_method",
    "state",
    "scope",
    "resource",
  ] as const satisfies readonly (keyof AuthorizeQuery)[];

  /** The request as the app sent it to this address: the consent JSON's input, unchanged. */
  function asked(): AuthorizeQuery {
    const params = new URLSearchParams(window.location.search);
    const query: AuthorizeQuery = {};
    for (const field of FIELDS) {
      const value = params.get(field);
      if (value !== null) query[field] = value;
    }
    return query;
  }

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "ready", answer: await call(identityConsentGet, asked()) };
    } catch (error) {
      view = {
        kind: "refused",
        error: error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0),
      };
    }
  }

  function sending() {
    if (view.kind === "ready") view = { ...view, sending: true };
  }

  // A refusal's `next` is a page of the hub's own (its sign-in), not one of this app's routes:
  // the browser goes there itself.
  function next(path: string) {
    window.location.assign(path);
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<ApproveView {view} onsending={sending} onretry={load} onnext={next} />
