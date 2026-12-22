<!-- /ops/tokens: reads what the person's AI calls cost through the generated client, sums them over another window on request, and opens one call's detail (TokensView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../api/call.ts";
  import { opsCallGet, opsTokensGet, opsToolListsGet } from "../../../../api/generated/ops.ts";
  import TokensView, { type TokensState } from "./TokensView.svelte";
  import { content } from "./content.ts";
  import { pageNav } from "../../../page-nav.ts";

  let view = $state<TokensState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) =>
    error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0);

  async function load(hours?: number) {
    if (view.kind === "shown") view = { ...view, reloading: true, call: undefined };
    else view = { kind: "loading" };
    try {
      const [tokens, lists] = await Promise.all([call(opsTokensGet, { hours }), call(opsToolListsGet, undefined)]);
      view = { kind: "shown", tokens, lists };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function open(seq: number) {
    if (view.kind !== "shown") return;
    view = { ...view, call: { kind: "loading", seq } };
    try {
      const detail = await call(opsCallGet, { seq });
      if (view.kind === "shown") view = { ...view, call: { kind: "shown", detail } };
    } catch (error) {
      if (view.kind === "shown") view = { ...view, call: { kind: "refused", seq, error: asApiError(error) } };
    }
  }

  function close() {
    if (view.kind === "shown") view = { ...view, call: undefined };
  }

  // A refusal's `next` is a page of the hub's own (its sign-in), not one of this app's routes:
  // the browser goes there itself.
  function next(path: string) {
    window.location.assign(path);
  }

  onMount(() => load());
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<TokensView
  {view}
  nav={nav()}
  onwindow={(hours) => load(hours)}
  onopen={open}
  onclose={close}
  onretry={() => load(view.kind === "shown" ? view.tokens.hours : undefined)}
  onnext={next}
/>
