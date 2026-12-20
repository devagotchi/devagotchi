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
    <p class="fact" aria-live="polite">{fact.text}</p>
    <div class="foot">
      {#if fact.source}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a fact's source, from the hub's knowledge -->
        <a class="source" href={fact.source} target="_blank" rel="noopener">{sourceLabel}</a>
      {/if}
      {#if facts.length > 1}
        <Button emphasis="quiet" onclick={() => (shown += 1)}>{nextLabel}</Button>
      {/if}
    </div>
  </Card>
{/if}

<style>
  .fact {
    margin: 0;
  }

  /* The source on the left, the next fact on the right: read, check, move on. */
  .foot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--cl-space-xs);
  }

  .source {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-small);
  }
</style>
