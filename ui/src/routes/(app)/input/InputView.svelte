<!-- InputView: what an AI asked its person for and the form that answers it (a secret in a password field, sent straight to the hub and never shown again), then what answering did, in each state the page can be in. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type { InputAnswered, InputRequest, Question } from "../../../api/generated/input.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import { content } from "./content.ts";

  export type InputState =
    | { kind: "loading" }
    | { kind: "refused"; error: ApiError }
    | {
        kind: "asking";
        request: InputRequest;
        /** The answers are on their way to the hub. */
        sending?: boolean;
        /** Why the last answer was not kept. */
        error?: ApiError;
      }
    | { kind: "answered"; request: InputRequest; answered: InputAnswered };

  interface Props {
    view: InputState;
    /** Sends the answers, by field: the hub checks them, and a secret goes to its sealed store. */
    onanswer?: (answers: Record<string, string>) => void;
    /** Reads the request again. */
    onretry?: () => void;
    /** Goes to a page of the hub's a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, onanswer, onretry, onnext }: Props = $props();

  /** What the person typed, by field. A secret's is emptied the moment it is sent. */
  let answers = $state<Record<string, string>>({});

  const questions = $derived(view.kind === "asking" ? view.request.questions : []);

  /** A secret left empty keeps the one already kept; every other question needs its answer. */
  const answered = (question: Question) => (question.class === "secret" && question.kept) || (answers[question.field] ?? "").trim() !== "";
  const ready = $derived(questions.every(answered));

  /** A `next` that is one of the hub's pages, rather than words to read. */
  const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");

  function hint(question: Question): string {
    return [
      question.hint ? content.asked.looks(question.hint) : "",
      question.class === "secret" ? content.asked.secretHint : "",
      question.kept ? content.asked.keptHint : "",
    ]
      .filter(Boolean)
      .join(" ");
  }

  /** Keeps what the person types: the fields take their value from here, one way, so a secret
   * emptied here is emptied on screen. */
  function typed(field: string) {
    return (event: Event & { currentTarget: HTMLInputElement | HTMLSelectElement }) => {
      answers[field] = event.currentTarget.value;
    };
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (view.kind !== "asking" || view.sending || !ready) return;
    const sent = Object.fromEntries(questions.map((question) => [question.field, (answers[question.field] ?? "").trim()]));
    // Nothing secret stays on the screen once sent, whatever the hub answers.
    for (const question of questions) {
      if (question.class === "secret") answers[question.field] = "";
    }
    onanswer?.(sent);
  }
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? title} live>
    {error.message}{#if error.next && !isPage(error.next)}&nbsp;{error.next}{/if}
    {#snippet next()}
      {#if isPage(error.next) && !error.next.startsWith(content.paths.here)}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>
          {content.refusals[error.code]?.action ?? content.goNext}
        </Button>
      {:else if onretry}
        <Button onclick={onretry}>{content.refusals[error.code]?.action ?? content.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet asked(request: InputRequest)}
  <p class="note">
    {request.asked_by ? content.asked.by(request.asked_by) : content.asked.byUnknown}.
    {content.asked.until(content.time(request.expires_at))}
  </p>
{/snippet}

<section class="input">
  <h1 class="title">{content.title}</h1>
  <p class="intro">{content.intro}</p>

  {#if view.kind === "loading"}
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, content.refusedTitle)}
  {:else if view.kind === "answered"}
    <Notice tone="success" title={content.answered.title} live>
      {content.recorded}: {view.answered.recorded}
    </Notice>
    <Card title={view.request.summary} headingLevel={2}>
      {@render asked(view.request)}
      <ul class="secrets">
        {#each view.answered.secrets as secret (secret.field)}
          <li><Badge tone="success">{content.answered.secret(secret.label)}</Badge></li>
        {/each}
      </ul>
      <p class="note">{content.answered.body}</p>
    </Card>
  {:else}
    {#if view.error}
      {@render refusal(view.error, content.answerRefused)}
    {/if}
    <Card title={view.request.summary} headingLevel={2}>
      {@render asked(view.request)}
      <form class="form" onsubmit={submit}>
        {#each questions as question (question.field)}
          {#if question.class === "secret"}
            <Field
              label={question.question}
              type="password"
              hint={hint(question)}
              value={answers[question.field] ?? ""}
              oninput={typed(question.field)}
              autocomplete="off"
              required={!question.kept}
            />
          {:else if question.choices.length > 0}
            <Select
              label={question.question}
              hint={hint(question) || undefined}
              options={[{ value: "", label: content.asked.choose }, ...question.choices.map((choice) => ({ value: choice, label: choice }))]}
              value={answers[question.field] ?? ""}
              onchange={typed(question.field)}
              required
            />
          {:else}
            <Field
              label={question.question}
              hint={hint(question) || undefined}
              value={answers[question.field] ?? ""}
              oninput={typed(question.field)}
              autocomplete="off"
              required
            />
          {/if}
          {#if question.link}
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the service's own page, from the engine's catalog -->
            <a class="link" href={question.link} target="_blank" rel="noreferrer">{content.asked.makeOne}</a>
          {/if}
        {/each}
        <div>
          <Button type="submit" tone="accent" emphasis="solid" busy={view.sending} disabled={!ready}>
            {view.sending ? content.asked.sending : content.asked.submit}
          </Button>
        </div>
      </form>
    </Card>
  {/if}
</section>

<style>
  .input {
    display: grid;
    gap: var(--cl-space-s);
    max-inline-size: var(--cl-size-measure);
    margin-inline: auto;
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .title {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .intro {
    margin: 0;
    color: var(--cl-color-text-muted);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-text-muted);
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
    margin-block-start: var(--cl-space-s);
  }

  .secrets {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    margin: var(--cl-space-s) 0;
    padding: 0;
    list-style: none;
  }

  .link {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-accent);
    font: var(--cl-type-label);
  }
</style>
