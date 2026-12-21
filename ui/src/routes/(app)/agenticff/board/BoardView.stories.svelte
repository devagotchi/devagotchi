<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { ApiError } from "../../../../api/call.ts";
  import BoardView from "./BoardView.svelte";
  import { busy, empty, NOW } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Projects/Board", component: BoardView });
</script>

<Story name="Every ticket" args={{ view: { kind: "shown", answer: busy }, now: NOW, project: "shop" }} />
<Story name="Working: who holds what" args={{ view: { kind: "shown", answer: busy }, now: NOW, project: "shop", filter: "working" }} />
<Story name="Blocked" args={{ view: { kind: "shown", answer: busy }, now: NOW, project: "shop", filter: "blocked" }} />
<Story name="Done" args={{ view: { kind: "shown", answer: busy }, now: NOW, project: "shop", filter: "done" }} />
<Story name="Searching by label" args={{ view: { kind: "shown", answer: busy }, now: NOW, project: "shop", search: "frontend" }} />
<Story name="Nothing matches the search" args={{ view: { kind: "shown", answer: busy }, now: NOW, project: "shop", search: "invoices" }} />
<Story name="No tickets yet" args={{ view: { kind: "shown", answer: empty }, now: NOW, project: "lab" }} />
<Story name="Reading" args={{ view: { kind: "loading" }, now: NOW, project: "shop" }} />
<Story name="No board in the address" args={{ view: { kind: "missing" }, now: NOW }} />
<Story
  name="No such board"
  args={{ view: { kind: "refused", error: new ApiError("unknown_board", "There is no board for the project shoe.", undefined, 404) }, now: NOW, project: "shoe" }}
/>
<Story
  name="Signed out"
  args={{ view: { kind: "refused", error: new ApiError("sign_in_required", "Sign in to see this board.", "/auth/login", 401) }, now: NOW, project: "shop" }}
/>
<Story
  name="Could not read"
  args={{
    view: { kind: "refused", error: new ApiError("issuer_unavailable", "The hub could not reach its store just now. Nothing changed; try again.", undefined, 503) },
    now: NOW,
    project: "shop",
  }}
/>
