<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { ApiError } from "../../../../api/call.ts";
  import TicketView from "./TicketView.svelte";
  import { approval, assigned, closed, fresh, justClosed, lapsed, NOW, readOnly, working } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Projects/Ticket", component: TicketView });

  const shown = (answer: typeof working) => ({ kind: "shown" as const, answer });
</script>

<Story name="An agent at work on it" args={{ view: shown(working), now: NOW, project: "shop", id: "shop-12" }} />
<Story name="Its holder stopped answering" args={{ view: shown(lapsed), now: NOW, project: "shop", id: "shop-12" }} />
<Story name="Assigned to you" args={{ view: shown(assigned), now: NOW, project: "shop", id: "shop-12" }} />
<Story name="An approval it asks for" args={{ view: shown(approval), now: NOW, project: "shop", id: "shop-21" }} />
<Story name="Just closed: undo for eight seconds" args={{ view: shown(justClosed), now: NOW, project: "shop", id: "shop-12" }} />
<Story name="Closed: it can be reopened" args={{ view: shown(closed), now: NOW, project: "shop", id: "shop-12" }} />
<Story name="Read only" args={{ view: shown(readOnly), now: NOW, project: "shop", id: "shop-12" }} />
<Story name="New: nothing yet" args={{ view: shown(fresh), now: NOW, project: "shop", id: "shop-30" }} />
<Story name="Closing" args={{ view: shown(working), now: NOW, project: "shop", id: "shop-12", busy: "close" }} />
<Story name="Sending a note" args={{ view: shown(working), now: NOW, project: "shop", id: "shop-12", busy: "note" }} />
<Story name="It changed while you looked" args={{ view: shown(assigned), now: NOW, project: "shop", id: "shop-12", outcome: { kind: "conflict" } }} />
<Story
  name="An agent holds it"
  args={{
    view: shown(working),
    now: NOW,
    project: "shop",
    id: "shop-12",
    outcome: { kind: "refused", doing: "change", error: new ApiError("held", "claude is working on shop-12; it can be closed once claude lets it go.", undefined, 409) },
  }}
/>
<Story
  name="The note was refused"
  args={{
    view: shown(working),
    now: NOW,
    project: "shop",
    id: "shop-12",
    outcome: { kind: "refused", doing: "note", error: new ApiError("invalid_request", "A note holds 1 to 10,000 characters.", undefined, 400) },
  }}
/>
<Story name="Reading" args={{ view: { kind: "loading" }, now: NOW, project: "shop", id: "shop-12" }} />
<Story name="No ticket in the address" args={{ view: { kind: "missing" }, now: NOW }} />
<Story
  name="No such ticket"
  args={{ view: { kind: "refused", error: new ApiError("unknown_ticket", "There is no ticket shop-99 on this board.", undefined, 404) }, now: NOW, project: "shop", id: "shop-99" }}
/>
<Story
  name="Signed out"
  args={{ view: { kind: "refused", error: new ApiError("sign_in_required", "Sign in to see this ticket.", "/auth/login", 401) }, now: NOW, project: "shop", id: "shop-12" }}
/>
