<!-- /cloud: Cloud Admin's own address opens its first page, the service's overview. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { cloud } from "../cloud.ts";
  import { sections } from "../sections.ts";

  const first = sections[0]?.href ?? cloud.paths.home;

  onMount(() => {
    // eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own first page, from a section's meta.ts
    void goto(first, { replaceState: true });
  });
</script>

<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own first page, from a section's meta.ts -->
<p><a href={first}>{cloud.opening}</a></p>
