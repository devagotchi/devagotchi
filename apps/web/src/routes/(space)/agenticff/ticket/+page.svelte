<!-- /agenticff/ticket?project=…&id=…: one ticket's whole story. The app is static files, so the ticket comes from the address. Reads it (agenticff_ticket_get) through the generated client, then again every few seconds while the tab is shown, counting each "ago" and the undo's seconds on the hub's clock between readings (TicketView). Sends the person's note (agenticff_ticket_note) and each change (agenticff_ticket_change) with the version shown; a change that meets a newer version reads the ticket again and says so. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../api/call.ts";
  import { agenticffTicketChange, agenticffTicketGet, agenticffTicketNote, type TicketAnswer } from "../../../../api/generated/agenticff.ts";
  import { content } from "./content.ts";
  import { noteOf, type Busy, type ChangeTo, type NoteDraft, type Outcome, type TicketState } from "./state.ts";
  import TicketView from "./TicketView.svelte";

  /** How often the ticket is read again while the page is shown. */
  const EVERY_MS = 5_000;
  /** How often the clock the page counts "ago" and the undo from moves on. */
  const TICK_MS = 1_000;

  let view = $state<TicketState>({ kind: "loading" });
  let project = $state<string | undefined>();
  let id = $state<string | undefined>();
  let busy = $state<Busy>();
  let outcome = $state<Outcome | undefined>();
  /** The hub's clock minus this browser's, from the last answer. */
  let skew = 0;
  let now = $state(Date.now());
  /** Moves on with every write, so a reading begun before it never replaces what it answered. */
  let writes = 0;

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  function show(answer: TicketAnswer) {
    skew = answer.server_now - Date.now();
    now = answer.server_now;
    view = { kind: "shown", answer };
  }

  async function load() {
    if (!project || !id) {
      view = { kind: "missing" };
      return;
    }
    const before = writes;
    try {
      const answer = await call(agenticffTicketGet, { project, id });
      if (before === writes) show(answer);
    } catch (error) {
      // A ticket already shown stays while one reading fails; the first reading shows why.
      if (view.kind !== "shown") view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function change(to: ChangeTo) {
    if (view.kind !== "shown" || busy) return;
    const { answer } = view;
    busy = to;
    outcome = undefined;
    writes += 1;
    try {
      show(await call(agenticffTicketChange, { project: answer.project, id: answer.ticket.card.id, to, version: answer.ticket.version }));
    } catch (error) {
      const refusal = asApiError(error);
      if (refusal.code === "version_conflict") {
        outcome = { kind: "conflict" };
        writes += 1;
        await load();
      } else {
        outcome = { kind: "refused", doing: "change", error: refusal };
      }
    } finally {
      busy = undefined;
    }
  }

  async function note(draft: NoteDraft): Promise<boolean> {
    if (view.kind !== "shown" || busy) return false;
    const { answer } = view;
    busy = "note";
    outcome = undefined;
    writes += 1;
    try {
      show(await call(agenticffTicketNote, noteOf(answer.project, answer.ticket.card.id, draft)));
      return true;
    } catch (error) {
      outcome = { kind: "refused", doing: "note", error: asApiError(error) };
      return false;
    } finally {
      busy = undefined;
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
    const address = new URLSearchParams(window.location.search);
    project = address.get("project")?.trim() || undefined;
    id = address.get("id")?.trim() || undefined;
    void load();
    const reading = window.setInterval(() => {
      if (document.visibilityState === "visible" && view.kind === "shown" && !busy) void load();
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
  <title>{view.kind === "shown" ? content.titleOf(view.answer.ticket.card.id, view.answer.ticket.card.title) : content.title}</title>
</svelte:head>

<TicketView {view} {now} {project} {id} {busy} {outcome} onchange={change} onnote={note} onretry={retry} onpage={page} />
