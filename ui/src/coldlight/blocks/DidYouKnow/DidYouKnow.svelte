<!-- DidYouKnow: a sourced factoid in a Card, one at a time. -->
<script lang="ts">
  import Button from "../../primitives/Button/Button.svelte";
  import Card from "../../primitives/Card/Card.svelte";

  interface Props {
    heading: string;
    facts: ReadonlyArray<{ text: string; source: string | null }>;
    start?: number;
    sourceLabel: string;
    nextLabel: string;
  }

  let { heading, facts, start = 0, sourceLabel, nextLabel }: Props = $props();

  let shown = $state(0);
  const index = $derived(facts.length === 0 ? 0 : (((start + shown) % facts.length) + facts.length) % facts.length);
  const fact = $derived(facts[index]);
</script>

{#if fact}
  <Card title={heading} headingLevel={2}>
    {#snippet actions()}
      {#if facts.length > 1}
        <Button emphasis="quiet" onclick={() => (shown += 1)}>{nextLabel}</Button>
      {/if}
    {/snippet}
    <p class="fact" aria-live="polite">{fact.text}</p>
    {#if fact.source}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a fact's source, from the hub's knowledge -->
      <a class="source" href={fact.source} target="_blank" rel="noopener">{sourceLabel}</a>
    {/if}
  </Card>
{/if}

<style>
  .fact {
    margin: 0;
  }

  .source {
    color: var(--cl-color-accent);
    font: var(--cl-type-small);
  }
</style>
