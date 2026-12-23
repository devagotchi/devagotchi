<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import PasswordField from "./PasswordField.svelte";
  import { meta, type PasswordWords } from "./PasswordField.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/PasswordField",
    component: PasswordField,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const words: PasswordWords = {
    show: "Show",
    hide: "Hide",
    strength: "Strength",
    levels: ["Too weak", "Weak", "Fair", "Good", "Strong"],
  };
  const purposes = Object.keys(meta.variants.purpose.values) as Array<keyof typeof meta.variants.purpose.values>;
</script>

<Story name="Every variant" asChild>
  {#each purposes as purpose (purpose)}
    <PasswordField label="Password ({purpose})" {words} {purpose} value="quiet lantern orchard" />
  {/each}
</Story>

<Story name="Empty" asChild>
  <PasswordField label="Choose a password" {words} hint="At least 8 characters. A short sentence is easy to remember." />
</Story>

<Story name="Too weak" asChild>
  <PasswordField label="Choose a password" {words} value="password123" />
</Story>

<Story name="Fair" asChild>
  <PasswordField label="Choose a password" {words} value="Lantern-42" />
</Story>

<Story name="Strong" asChild>
  <PasswordField label="Choose a password" {words} value="a quiet lantern by the orchard" />
</Story>

<Story name="Refused by the hub" asChild>
  <PasswordField label="Choose a password" {words} value="ada-lovelace" known={["ada"]} error="Leave your username and email out of your password." />
</Story>

<Story name="Signing in" asChild>
  <PasswordField label="Password" {words} purpose="current" value="whatever they typed" />
</Story>
