<!-- InviteMessage: what an invite says to its person (POA&M 316), as the engine wrote it from its plan, grant, the team's note and its offers: who it goes to, its subject, what they receive, the note, the offers, and the whole message to copy. Before it is made, a preview; once made, whether it was emailed, or the message to hand over, its link in it. Draws only. -->
<script lang="ts">
  import type { InviteMessage } from "../../../../../api/generated/tenancy.ts";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import { content } from "./content.ts";

  interface Props {
    message: InviteMessage;
    /** `preview` before it is made; once made, how it went out: `email` or `link`. */
    sent: "preview" | "email" | "link";
    /** Why the email was not sent, when the mail server refused it. */
    emailError?: string | null;
  }

  let { message, sent, emailError }: Props = $props();

  const t = content.message;
  const made = content.made;
  const title = $derived(sent === "preview" ? t.preview : made.title);
  const tone = $derived(sent === "preview" ? "info" : emailError ? "warning" : "success");
  const said = $derived(
    sent === "email" && message.to ? t.emailed(message.to) : sent === "link" ? (emailError ? t.emailFailed : t.handOver) : "",
  );
</script>

<Notice {tone} {title} live={sent !== "preview"}>
  {#if said}<p class="lead">{said}</p>{/if}
  {#if emailError}<p class="note">{emailError}</p>{/if}
  <dl class="facts">
    <dt>{t.subject}</dt>
    <dd>{message.subject}</dd>
    <dt>{t.toLabel}</dt>
    <dd>{message.to ?? t.toAnyone}</dd>
  </dl>
  {#if message.receives.length > 0}
    <List items={message.receives} key={(line) => line} label={t.receives} density="compact">
      {#snippet item(line)}{line}{/snippet}
    </List>
  {/if}
  {#if message.note}
    <p class="note">{t.note}</p>
    <blockquote class="quote">{message.note}</blockquote>
  {/if}
  {#if message.offers.length > 0}
    <List items={message.offers} key={(line) => line} label={t.offers} density="compact">
      {#snippet item(line)}{line}{/snippet}
    </List>
  {/if}
  {#if sent !== "email"}
    <span class="note">{t.whole}</span>
    <Code display="text" code={message.body} copyLabel={made.copy} copiedLabel={made.copied} copyFailedLabel={made.copyFailed} />
  {/if}
</Notice>

<style>
  .lead {
    margin: 0 0 var(--cl-space-xs);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .facts {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--cl-space-3xs) var(--cl-space-s);
    margin: 0 0 var(--cl-space-xs);
  }

  .facts dt {
    font: var(--cl-type-label);
  }

  .facts dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .quote {
    margin: var(--cl-space-xs) 0;
    padding-inline-start: var(--cl-space-s);
    border-inline-start: var(--cl-line-thick) solid var(--cl-color-accent-fg);
    white-space: pre-line;
  }
</style>
