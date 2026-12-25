<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import UserMenu from "./UserMenu.svelte";
  import { meta } from "./UserMenu.variants.ts";

  const { Story } = defineMeta({
    title: "Patterns/UserMenu",
    component: UserMenu,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });
</script>

<Story
  name="A customer who is an operator"
  args={{
    name: "Jesse Example",
    role: "Operator",
    label: "Your menu",
    closeLabel: "Close",
    here: "In your dashboard",
    items: [
      { label: "Cloud Admin", href: "/cloud", switch: true, detail: "Run the service: customers, plans, settings" },
      { label: "Your account", href: "/account" },
    ],
    signOut: { label: "Sign out", action: "/auth/logout" },
  }}
/>

<Story
  name="In Cloud Admin"
  args={{
    name: "Jesse Example",
    role: "Operator",
    label: "Your menu",
    closeLabel: "Close",
    view: "admin",
    here: "In Cloud Admin",
    items: [
      { label: "Back to my dashboard", href: "/home", switch: true, detail: "Your machines, AI apps and activity" },
      { label: "Your account", href: "/account" },
    ],
    signOut: { label: "Sign out", action: "/auth/logout" },
  }}
/>
