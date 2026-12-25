<!-- /feedback: the hub's own page where a person writes feedback. It reads the person's draft through the generated client; its button opens the owner's address with what they wrote, in a new tab, so their browser or email app sends it and the hub sends nothing (FeedbackView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import { feedbackGet } from "../../../api/generated/feedback.ts";
  import FeedbackView, { type FeedbackState } from "./FeedbackView.svelte";
  import { content } from "./content.ts";

  let view = $state<FeedbackState>({ kind: "loading" });

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "ready", draft: await call(feedbackGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0) };
    }
  }

  function send(url: string) {
    window.open(url, "_blank", "noopener,noreferrer");
  }

  function copy(text: string) {
    void navigator.clipboard?.writeText(text);
  }

  // A refusal's `next` is a page of the hub's own (its sign-in), not one of this app's routes:
  // the browser goes there itself.
  function next(path: string) {
    window.location.assign(path);
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<FeedbackView {view} onsend={send} oncopy={copy} onretry={load} onnext={next} />
