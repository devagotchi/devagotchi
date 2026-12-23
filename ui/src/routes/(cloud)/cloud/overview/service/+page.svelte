<!-- /cloud/overview/service: Overview's Summary, the service at a glance. Reads the console, what everyone used over a range of days and the service through the generated client, together (OverviewView); how far setup is comes with the service's answer, the engine's own count. The customers and the usage are each shown by the engine's own answer to this viewer (`permitted`): a role without one of them opens the page without that tile. A new range reads usage again. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { identityBuiltinGet, type BuiltinAnswer } from "../../../../../api/generated/identity.ts";
  import { tenancyConsoleGet, tenancyServiceGet, tenancyUsageGet } from "../../../../../api/generated/tenancy.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "../../content.ts";
  import { permitted, type OverviewState } from "../../state.ts";
  import OverviewView from "./OverviewView.svelte";

  let view = $state<OverviewState>({ kind: "loading" });
  /** The built-in account (ADR 0020): extra, so a refusal leaves the overview as it is. */
  let builtin = $state<BuiltinAnswer | undefined>();
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load(days?: number) {
    try {
      const [console, usage, service] = await Promise.all([
        permitted(call(tenancyConsoleGet, undefined)),
        permitted(call(tenancyUsageGet, { days: days ?? null })),
        call(tenancyServiceGet, undefined),
      ]);
      view = { kind: "shown", console, usage, service };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function retry() {
    view = { kind: "loading" };
    await load();
  }

  function next(path: string) {
    window.location.assign(path);
  }

  onMount(() => {
    void load();
    call(identityBuiltinGet, undefined)
      .then((answer) => (builtin = answer))
      .catch(() => {});
  });
</script>

<svelte:head>
  <title>{content.overview.title} · {content.title}</title>
</svelte:head>

<OverviewView {view} {builtin} nav={nav()} onrange={(days) => void load(days)} onretry={retry} onnext={next} />
