<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Select from "./Select.svelte";
  import { meta, type SelectOption } from "./Select.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Select",
    component: Select,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const widths = Object.keys(meta.variants.width.values) as Array<keyof typeof meta.variants.width.values>;
  const regions: SelectOption[] = [
    { value: "eu", label: "Europe" },
    { value: "us", label: "United States" },
    { value: "ap", label: "Asia Pacific (full)", disabled: true },
  ];
</script>

<Story name="Every variant" asChild>
  {#each widths as width (width)}
    <Select {width} label="Region ({width})" options={regions} value="eu" />
  {/each}
</Story>

<Story name="With a hint" asChild>
  <Select label="Region" options={regions} hint="Where this board's data is kept." />
</Story>

<Story name="Error" asChild>
  <Select
    label="Region"
    options={regions}
    value="us"
    error="Your organisation keeps its data in Europe. Choose Europe, or ask an owner to change the policy."
  />
</Story>

<Story name="Required" asChild>
  <Select label="Region (required)" options={regions} required />
</Story>

<Story name="Label hidden" asChild>
  <Select label="Region of the first board" options={regions} value="eu" width="fit" labelHidden />
</Story>

<Story name="Disabled" asChild>
  <Select label="Region" options={regions} value="eu" hint="Set by your organisation." disabled />
</Story>
