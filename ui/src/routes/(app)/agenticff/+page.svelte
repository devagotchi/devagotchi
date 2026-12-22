<!-- /agenticff: the person's projects. Reads every board they work on (agenticff_boards_list) through the generated client, then again every few seconds while the tab is shown, and counts each "ago" on the hub's clock between readings, so a heartbeat ages as it is watched (ProjectsView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import { agenticffBoardsList } from "../../../api/generated/agenticff.ts";
  import { content } from "./content.ts";
  import ProjectsView from "./ProjectsView.svelte";
  import type { ProjectsState } from "./state.ts";
  import { pageNav } from "../../page-nav.ts";

  /** How often the boards are read again while the page is shown. */
  const EVERY_MS = 5_000;
  /** How often the clock the page counts "ago" from moves on. */
  const TICK_MS = 1_000;

  let view = $state<ProjectsState>({ kind: "loading" });
  const nav = pageNav();
  /** The hub's clock minus this browser's, from the last answer. */
  let skew = 0;
  let now = $state(Date.now());

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    try {
      const answer = await call(agenticffBoardsList, undefined);
      skew = answer.server_now - Date.now();
      now = answer.server_now;
      view = { kind: "shown", answer };
    } catch (error) {
      // Boards already shown stay while one reading fails; the first reading shows why.
      if (view.kind !== "shown") view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function retry() {
    view = { kind: "loading" };
    await load();
  }

  function page(path: string) {
    window.location.assign(path);
  }

  onMount(() => {
    void load();
    const reading = window.setInterval(() => {
      if (document.visibilityState === "visible" && view.kind === "shown") void load();
    }, EVERY_MS);
    const ticking = window.setInterval(() => {
      if (document.visibilityState === "visible") now = Date.now() + skew;
    }, TICK_MS);
    return () => {
      window.clearInterval(reading);
      window.clearInterval(ticking);
    };
  });
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<ProjectsView {view} nav={nav()} {now} onretry={retry} onpage={page} />
