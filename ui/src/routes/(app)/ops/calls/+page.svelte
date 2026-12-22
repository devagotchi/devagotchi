<!-- /ops/calls: reads the hub's build, the person's dev stats and newest calls through the generated client, switches dev stats, and exports one diagnostics bundle to save or share (CallsView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../api/call.ts";
  import { buffered } from "../../../../api/buffer.ts";
  import type { DiagnosticsMade } from "../../../../api/generated/ops.ts";
  import { opsDevStatsGet, opsDevStatsSet, opsDiagnosticsExport, opsTokensGet } from "../../../../api/generated/ops.ts";
  import CallsView, { type CallsState } from "./CallsView.svelte";
  import { content } from "./content.ts";
  import { pageNav } from "../../../page-nav.ts";

  let view = $state<CallsState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) =>
    error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0);

  async function load() {
    view = { kind: "loading" };
    try {
      const [stats, tokens] = await Promise.all([call(opsDevStatsGet, undefined), call(opsTokensGet, { hours: 24 })]);
      view = { kind: "shown", stats, tokens };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function toggle(on: boolean) {
    if (view.kind !== "shown") return;
    view = { ...view, switching: true };
    try {
      const stats = await call(opsDevStatsSet, { on });
      if (view.kind === "shown") view = { ...view, stats, switching: false };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function exportBundle() {
    if (view.kind !== "shown") return;
    view = { ...view, exported: { kind: "making" } };
    try {
      const made = await call(opsDiagnosticsExport, { hours: 24, client: buffered(), user_agent: navigator.userAgent });
      const canShare = typeof navigator.canShare === "function" && navigator.canShare({ files: [file(made)] });
      if (view.kind === "shown") view = { ...view, exported: { kind: "made", made, canShare } };
    } catch (error) {
      if (view.kind === "shown") view = { ...view, exported: { kind: "refused", error: asApiError(error) } };
    }
  }

  /** The bundle as a file: its zip bytes, decoded from the answer. */
  function file(made: DiagnosticsMade): File {
    const bytes = Uint8Array.from(atob(made.zip_base64), (char) => char.charCodeAt(0));
    return new File([bytes], made.name, { type: "application/zip" });
  }

  function save(made: DiagnosticsMade) {
    const url = URL.createObjectURL(file(made));
    const link = document.createElement("a");
    link.href = url;
    link.download = made.name;
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 10_000);
  }

  async function share(made: DiagnosticsMade) {
    try {
      await navigator.share({ files: [file(made)], title: made.name });
    } catch {
      // The person closed the share sheet: nothing to say.
    }
  }

  // A refusal's `next` is a page of the hub's own (its sign-in), not one of this app's routes.
  function next(path: string) {
    window.location.assign(path);
  }

  onMount(() => load());
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<CallsView {view} nav={nav()} ontoggle={toggle} onexport={exportBundle} onsave={save} onshare={share} onretry={load} onnext={next} />
