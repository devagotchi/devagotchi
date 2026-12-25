<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Code from "./Code.svelte";
  import { meta } from "./Code.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Code",
    component: Code,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const message = "Your account is ready.\n\nIf you choose to accept this early access, you will receive full access during early release and testing.\n\nThe team";
  const config = `[hub]
listen = "0.0.0.0:8443"
storage = "postgres://app@localhost:55432/app?sslmode=disable&application_name=app-hub"`;
</script>

<Story name="Every display" asChild>
  <Code code="hub serve --config hub.toml" language="bash" />
  <p>
    The hub reads <Code display="inline" code="~/.config/hub/hub.toml" /> when it starts.
  </p>
</Story>

<Story name="Block with copy" asChild>
  <Code code="hub machine add --name office-pc" language="bash" copyLabel="Copy" copiedLabel="Copied" />
</Story>

<Story name="Block without language or copy" asChild>
  <Code code="d6f1c2a9-3b7e-4f0a-9c1d-5e8b2a7f4c33" />
</Story>

<Story name="Long lines, scrolling inside" asChild>
  <div style:max-inline-size="40ch">
    <Code code={config} language="toml" copyLabel="Copy" copiedLabel="Copied" />
  </div>
</Story>

<Story name="Text that wraps, a link and a message" asChild>
  <div style:max-inline-size="40ch" style:display="grid" style:gap="0.75rem">
    <Code display="text" code="https://hub.example.com/join#dgl_FzgcK1-V-plAke9BJcNe33dZBV2JaoNyw1MCuE5Tl0Qa" copyLabel="Copy" copiedLabel="Copied" />
    <Code display="text" code={message} copyLabel="Copy" copiedLabel="Copied" />
  </div>
</Story>

<Story name="Inline with copy" asChild>
  <p>
    Your token starts <Code display="inline" code="dg_7f3a" copyLabel="Copy" copiedLabel="Copied" />.
  </p>
</Story>

<Story name="Inline, long, wrapping" asChild>
  <p style:max-inline-size="30ch">
    Logs are under <Code display="inline" code="C:\Users\you\project\ui\node_modules\.cache\storybook" />.
  </p>
</Story>
