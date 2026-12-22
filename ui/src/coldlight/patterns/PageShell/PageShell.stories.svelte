<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Badge from "../../primitives/Badge/Badge.svelte";
  import Button from "../../primitives/Button/Button.svelte";
  import Card from "../../primitives/Card/Card.svelte";
  import PageShell from "./PageShell.svelte";
  import { meta, type PageNav } from "./PageShell.variants.ts";

  const { Story } = defineMeta({
    title: "Patterns/PageShell",
    component: PageShell,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  // A section of four pages, the second shown; the frame never follows the links.
  const settings: PageNav = {
    section: "Settings",
    label: "Settings pages",
    tabs: [
      { id: "service", label: "Service", href: "#service" },
      { id: "dns", label: "Domain", href: "#dns", current: true },
      { id: "updates", label: "Updates", href: "#updates" },
      { id: "email", label: "Email", href: "#email" },
    ],
  };

  const alone: PageNav = { section: "Revenue", label: "Revenue pages", tabs: [{ id: "plans", label: "Plans and prices", href: "#plans", current: true }] };
</script>

{#snippet body()}
  <Card title="Addresses">
    <p>The public site, the app, sign-in and the AI address, each with its record.</p>
  </Card>
{/snippet}

{#snippet right()}
  <Badge tone="success">All 7 right</Badge>
{/snippet}

{#snippet check()}
  <Button>Check again</Button>
{/snippet}

{#snippet how()}
  <p>Each address needs one record at your DNS provider. A connected provider sets them for you; otherwise each one shows what to enter.</p>
{/snippet}

<Story name="Name and summary" asChild>
  <PageShell title="Domain" summary="Where each of your addresses points.">{@render body()}</PageShell>
</Story>

<Story name="In a section, with its pages as tabs" asChild>
  <PageShell title="Domain" summary="Where each of your addresses points." nav={settings}>{@render body()}</PageShell>
</Story>

<Story name="With status, main action and how it works" asChild>
  <PageShell title="Domain" summary="Where each of your addresses points." nav={settings} status={right} action={check} helpLabel="How this works" help={how}>
    {@render body()}
  </PageShell>
</Story>

<Story name="A section of one page, no tabs" asChild>
  <PageShell title="Plans and prices" summary="What customers choose from." nav={alone}>{@render body()}</PageShell>
</Story>

<Story name="Reading width, for a form" asChild>
  <PageShell title="Service" summary="How the service behaves while it runs." width="reading" nav={settings}>{@render body()}</PageShell>
</Story>

<Story name="On a phone" asChild>
  <div style:max-inline-size="390px">
    <PageShell title="Domain" summary="Where each of your addresses points." nav={settings} status={right} action={check} helpLabel="How this works" help={how}>
      {@render body()}
    </PageShell>
  </div>
</Story>
