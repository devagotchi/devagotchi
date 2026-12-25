<!-- /agenticff/board?project=…: one board. The app is static files, so the board comes from the address (project, and the chosen state and search, so a view can be shared). Reads the board (agenticff_board_get) through the generated client, then again every few seconds while the tab is shown, counting each "ago" on the hub's clock between readings (BoardView). The chosen state and search go back into the address as they change. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { ApiError, call } from "../../../../api/call.ts";
  import { agenticffBoardGet } from "../../../../api/generated/agenticff.ts";
  import BoardView from "./BoardView.svelte";
  import { content } from "./content.ts";
  import { isBucket, type BoardState, type Bucket } from "./state.ts";

  /** How often the board is read again while the page is shown. */
  const EVERY_MS = 5_000;
  /** How often the clock the page counts "ago" from moves on. */
  const TICK_MS = 1_000;

  let view = $state<BoardState>({ kind: "loading" });
  let project = $state<string | undefined>();
  let filter = $state<Bucket>("all");
  let search = $state("");
  /** The address has been read, so changes are the person's own. */
  let ready = $state(false);
  /** The hub's clock minus this browser's, from the last answer. */
  let skew = 0;
  let now = $state(Date.now());

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    if (!project) {
      view = { kind: "missing" };
      return;
    }
    try {
      const answer = await call(agenticffBoardGet, { project });
      skew = answer.server_now - Date.now();
      now = answer.server_now;
      view = { kind: "shown", answer };
    } catch (error) {
      // A board already shown stays while one reading fails; the first reading shows why.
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

  // The chosen state and the search, in the address: replaced, not pushed, so Back leaves the board.
  $effect(() => {
    if (!ready || !project) return;
    const next = content.paths.board(project, filter === "all" ? undefined : filter, search.trim() === "" ? undefined : search.trim());
    if (next === `${window.location.pathname}${window.location.search}`) return;
    // eslint-disable-next-line svelte/no-navigation-without-resolve -- this same page, its query changed in place
    goto(next, { shallow: true, replace: true }).catch(() => {});
  });

  onMount(() => {
    const address = new URLSearchParams(window.location.search);
    project = address.get("project")?.trim() || undefined;
    const state = address.get("state");
    if (isBucket(state)) filter = state;
    search = address.get("q") ?? "";
    ready = true;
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
  <title>{view.kind === "shown" ? content.titleOf(view.answer.board.name) : content.title}</title>
</svelte:head>

<BoardView {view} {now} {project} bind:filter bind:search onretry={retry} onpage={page} />
