<!-- /input?request=<id>: the hub's own page where a person answers what their AI asked for. It reads the request through the generated client and sends the answers; a secret goes from here to the hub's sealed store and never to the AI (InputView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import { inputGet, inputSubmit } from "../../../api/generated/input.ts";
  import InputView, { type InputState } from "./InputView.svelte";
  import { content } from "./content.ts";

  let view = $state<InputState>({ kind: "loading" });

  /** Refusals after which the request takes no answer here: the page says so instead of the form. */
  const ENDED = ["input_not_yours", "input_expired", "input_answered", "sign_in_required", "not_from_this_hub"];

  const asApiError = (error: unknown) =>
    error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0);

  /** The request's id, from the link the AI handed over. */
  function requested(): string | undefined {
    return new URLSearchParams(window.location.search).get(content.paths.request) ?? undefined;
  }

  async function load() {
    const id = requested();
    if (!id) {
      const { code, message, next } = content.noRequest;
      view = { kind: "refused", error: new ApiError(code, message, next, 0) };
      return;
    }
    view = { kind: "loading" };
    try {
      view = { kind: "asking", request: await call(inputGet, { id }) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function answer(answers: Record<string, string>) {
    if (view.kind !== "asking" || view.sending) return;
    const request = view.request;
    view = { kind: "asking", request, sending: true };
    try {
      view = { kind: "answered", request, answered: await call(inputSubmit, { id: request.id, answers }) };
    } catch (error) {
      const refused = asApiError(error);
      view = ENDED.includes(refused.code) ? { kind: "refused", error: refused } : { kind: "asking", request, error: refused };
    }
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

<InputView {view} onanswer={answer} onretry={load} onnext={next} />
