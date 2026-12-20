<!-- Health: how the service runs, read from the engine (tenancy_service_get): the build customers use, its channel, whether each customer's rows are held apart, how customers sign in, whether email works, and the team. Each figure has a tooltip that says what it means. -->
<script lang="ts">
  import type { ServiceAnswer } from "../../../../../api/generated/tenancy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Tooltip from "#coldlight/primitives/Tooltip/Tooltip.svelte";
  import { content } from "../../content.ts";

  interface Props {
    service: ServiceAnswer;
  }

  let { service }: Props = $props();

  const t = content.health;
  const signIn = $derived(
    service.sign_in.length === 0 ? t.passwordOnly : [t.passwordOnly, ...service.sign_in.map((provider) => provider.label)].join(", "),
  );
</script>

<section class="health" aria-labelledby="health-title">
  <h2 id="health-title" class="heading">{t.title}</h2>
  <dl class="figures">
    <div class="figure">
      <dt>
        <Tooltip text={t.buildTip}>
          {#snippet children(described)}
            <button type="button" class="term" {...described}>{t.build}</button>
          {/snippet}
        </Tooltip>
      </dt>
      <dd><code>{service.build}</code> <span class="small">{t.channel}: {service.channel}</span></dd>
    </div>
    <div class="figure">
      <dt>
        <Tooltip text={t.isolationTip}>
          {#snippet children(described)}
            <button type="button" class="term" {...described}>{t.isolation}</button>
          {/snippet}
        </Tooltip>
      </dt>
      <dd><Badge tone={service.tenant_isolation ? "success" : "danger"}>{service.tenant_isolation ? t.on : t.off}</Badge></dd>
    </div>
    <div class="figure">
      <dt>
        <Tooltip text={t.signInTip}>
          {#snippet children(described)}
            <button type="button" class="term" {...described}>{t.signIn}</button>
          {/snippet}
        </Tooltip>
      </dt>
      <dd>{signIn}</dd>
    </div>
    <div class="figure">
      <dt>
        <Tooltip text={t.mailTip}>
          {#snippet children(described)}
            <button type="button" class="term" {...described}>{t.mail}</button>
          {/snippet}
        </Tooltip>
      </dt>
      <dd><Badge tone={service.mail ? "success" : "warning"}>{service.mail ? t.ready : t.notSet}</Badge></dd>
    </div>
    <div class="figure">
      <dt>
        <Tooltip text={t.teamTip}>
          {#snippet children(described)}
            <button type="button" class="term" {...described}>{t.team}</button>
          {/snippet}
        </Tooltip>
      </dt>
      <dd>{t.teamCount(service.operators, service.staff)}</dd>
    </div>
  </dl>
</section>

<style>
  .health {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .heading {
    margin: 0;
    font: var(--cl-type-title);
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(22ch, 1fr));
    gap: var(--cl-space-s);
    margin: 0;
  }

  .figure {
    display: grid;
    gap: var(--cl-space-3xs);
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
  }

  .figure dt {
    margin: 0;
  }

  .term {
    padding: 0;
    border: 0;
    background: none;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
    text-decoration: underline dotted;
    cursor: help;
  }

  .term:focus-visible {
    outline: var(--cl-focus-width) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-focus-offset);
  }

  .figure dd {
    margin: 0;
  }

  .small {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }
</style>
