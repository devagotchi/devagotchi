<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import MoveGuestView from "./MoveGuestView.svelte";
  import { clashing, expired, nameTaken, preview, receipt, unavailable } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Move guest account",
    component: MoveGuestView,
  });
</script>

<Story name="Loading" asChild>
  <MoveGuestView view={{ kind: "loading" }} />
</Story>

<Story name="Refused" asChild>
  <MoveGuestView view={{ kind: "refused", error: expired }} onnext={() => {}} />
</Story>

<Story name="Error" asChild>
  <MoveGuestView view={{ kind: "refused", error: unavailable }} onretry={() => {}} />
</Story>

<Story name="Full" asChild>
  <MoveGuestView view={{ kind: "preview", preview }} onconfirm={() => {}} />
</Story>

<Story name="Conflict" asChild>
  <MoveGuestView view={{ kind: "preview", preview: clashing }} onconfirm={() => {}} />
</Story>

<Story name="Moving" asChild>
  <MoveGuestView view={{ kind: "preview", preview, confirming: true }} />
</Story>

<Story name="Move refused" asChild>
  <MoveGuestView view={{ kind: "preview", preview: clashing, error: nameTaken }} onconfirm={() => {}} onretry={() => {}} />
</Story>

<Story name="Done" asChild>
  <MoveGuestView view={{ kind: "done", receipt }} />
</Story>
