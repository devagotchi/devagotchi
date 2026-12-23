<!-- /cloud: Cloud Admin's own address opens the first page the one answer opens to this person. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { access } from "../../access.svelte.ts";
  import { cloud } from "../cloud.ts";
  import { sectionsFor } from "../section.ts";
  import { sections } from "../sections.ts";

  const answer = access();
  const first = $derived(sectionsFor(sections, answer?.answer)[0]?.href ?? cloud.paths.home);

  $effect(() => {
    // eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own first page, from a section's meta.ts
    if (answer?.answer) void goto(first, { replaceState: true });
  });
</script>

<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own first page, from a section's meta.ts -->
<p><a href={first}>{cloud.opening}</a></p>
