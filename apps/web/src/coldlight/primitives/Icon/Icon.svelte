<!-- Icon: one of Lucide's line icons, at ColdLight's icon size, drawn in the colour of the text around it, so whatever lights the text lights the icon. Hidden from screen readers unless it has a label. Its meta is in Icon.variants.ts. -->
<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";

  interface Props {
    of: LucideIcon;
    label?: string;
  }

  let { of: Drawing, label }: Props = $props();
</script>

<span class="icon" role={label ? "img" : undefined} aria-label={label} aria-hidden={label ? undefined : "true"}>
  <Drawing size="100%" strokeWidth={1.75} absoluteStrokeWidth />
</span>

<style>
  .icon {
    display: inline-flex;
    flex: none;
    inline-size: var(--cl-size-icon);
    block-size: var(--cl-size-icon);
    color: inherit;
  }
</style>
