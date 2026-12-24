<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import RequestsView from "./RequestsView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Cloud Admin/Requests/Talk to an expert", component: RequestsView });
</script>

<Story name="Loading" args={{ view: { kind: "loading" } }} />

<Story name="Refused" args={{ view: { kind: "refused", error: fixtures.store } }} />

<Story name="Nothing yet" args={{ view: { kind: "shown", requests: fixtures.empty } }} />

<Story name="Waiting and answered" args={{ view: { kind: "shown", requests: fixtures.some } }} />

<Story name="Answering" args={{ view: { kind: "shown", requests: fixtures.some, busy: fixtures.waitingId } }} />

<Story name="Just answered" args={{ view: { kind: "shown", requests: fixtures.some, recorded: "Answered the request req_0123456789abcdef by email" } }} />

<Story name="Someone got there first" args={{ view: { kind: "shown", requests: fixtures.some, error: fixtures.settledAlready } }} />

<Story name="No email yet" args={{ view: { kind: "shown", requests: fixtures.noMail } }} />

<Story name="Nobody told of new ones" args={{ view: { kind: "shown", requests: fixtures.unheard } }} />

<Story name="Staff who only read" args={{ view: { kind: "shown", requests: fixtures.readOnly } }} />
