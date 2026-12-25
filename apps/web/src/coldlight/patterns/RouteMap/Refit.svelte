<!-- Refit: inside a RouteMap's SvelteFlow, glides the view to fit every end again whenever `on` changes (a panel opening beside the map, or closing); at once under reduced motion. -->
<script lang="ts">
  import { useSvelteFlow } from "@xyflow/svelte";
  import { reducedMotion } from "../../motion/springs.ts";
  import { springs } from "../../tokens/build/springs.ts";

  let { on }: { on: unknown } = $props();
  const { fitView } = useSvelteFlow();

  $effect(() => {
    void on;
    // After the map has its new size: two frames, one for the layout and one for SvelteFlow's measure.
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => {
        void fitView({ padding: 0.12, duration: reducedMotion() ? 0 : springs.settle.visualDuration * 1000 });
      });
    });
    return () => cancelAnimationFrame(frame);
  });
</script>
