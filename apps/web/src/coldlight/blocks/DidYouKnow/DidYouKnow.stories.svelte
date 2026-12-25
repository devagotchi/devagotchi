<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import DidYouKnow from "./DidYouKnow.svelte";
  import { meta } from "./DidYouKnow.variants.ts";

  const { Story } = defineMeta({
    title: "Blocks/DidYouKnow",
    component: DidYouKnow,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const words = { heading: "Did you know?", sourceLabel: "Source", nextLabel: "Another" };
  const facts = [
    {
      text: "Limits on work in progress come from Kanban, which began in Toyota's factories: cards controlled how much was made at a time.",
      source: "https://en.wikipedia.org/wiki/Kanban",
    },
    {
      text: "SSH was written in 1995 by Tatu Ylönen, after a password-sniffing attack on his university's network.",
      source: "https://en.wikipedia.org/wiki/Secure_Shell",
    },
  ];
</script>

<Story name="Several facts" asChild>
  <DidYouKnow {...words} {facts} />
</Story>

<Story name="One fact" asChild>
  <DidYouKnow {...words} facts={facts.slice(0, 1)} />
</Story>
