<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Field from "./Field.svelte";
  import { meta, type FieldType } from "./Field.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Field",
    component: Field,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const widths = Object.keys(meta.variants.width.values) as Array<keyof typeof meta.variants.width.values>;
  const types: FieldType[] = ["text", "email", "password", "url", "search", "number"];
</script>

<Story name="Every variant" asChild>
  {#each widths as width (width)}
    <Field {width} label="Machine name ({width})" value="office-pc" />
  {/each}
</Story>

<Story name="Every type" asChild>
  {#each types as type (type)}
    <Field {type} label="A {type} field" />
  {/each}
</Story>

<Story name="With a hint" asChild>
  <Field label="Email" type="email" autocomplete="email" hint="We send the sign-in link here." />
</Story>

<Story name="Error" asChild>
  <Field
    label="Port"
    type="number"
    value={80}
    hint="Between 1024 and 65535."
    error="Port 80 needs administrator rights on this machine. Choose a port from 1024 up, such as 8080."
  />
</Story>

<Story name="Required" asChild>
  <Field label="Name (required)" required />
</Story>

<Story name="Disabled" asChild>
  <Field label="Hub URL" type="url" value="https://hub.example" hint="Set by your organisation." disabled />
</Story>

<Story name="Multiline" asChild>
  <Field label="Description" multiline hint="What this machine is for." />
</Story>

<Story name="With a limit" asChild>
  <Field label="Search title" hint="What a search engine shows as the link." limit={60} value="Run your AI on your own servers" count={(n, most) => `${n} of ${most} characters`} />
</Story>

<Story name="Over its limit" asChild>
  <Field
    label="Description"
    multiline
    limit={60}
    value="A description that runs on past what a search engine shows before it cuts the words short."
    count={(n, most) => `${n} of ${most} characters`}
    error="It holds at most 60 characters."
  />
</Story>
