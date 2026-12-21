<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { SessionAnswer } from "../../api/generated/identity.ts";
  import AppNav from "./AppNav.svelte";
  import type { DomainMeta } from "./domain.ts";
  import { everyPermission } from "../(cloud)/section.ts";
  import { domainsOf } from "./shell.ts";

  const domains = domainsOf(import.meta.glob<{ meta: DomainMeta }>("./*/meta.ts", { eager: true }));

  const customer: SessionAnswer = { signed_in: true, name: "Sam", staff: false, operator: false, settings: false, permissions: [] };
  const operator: SessionAnswer = { signed_in: true, name: "Jesse", staff: true, operator: true, settings: true, permissions: everyPermission };

  // The shell at a phone's size and a computer's: the same component, laid out by the width.
  const viewports = {
    phone: { name: "Phone (390 × 844)", styles: { width: "390px", height: "844px" }, type: "mobile" },
    computer: { name: "Computer (1280 × 800)", styles: { width: "1280px", height: "800px" }, type: "desktop" },
  } as const;
  const phone = { viewport: { value: "phone", isRotated: false } };
  const computer = { viewport: { value: "computer", isRotated: false } };

  const { Story } = defineMeta({
    title: "Shell/Navigation",
    component: AppNav,
    parameters: { viewport: { options: viewports } },
  });
</script>

<script lang="ts">
  let phonePage = $state<HTMLElement>();
  let computerPage = $state<HTMLElement>();
</script>

{#snippet page()}
  <h1>Good morning, Sam</h1>
  <p>Two machines are online and one ask waits for you.</p>
  {#each ["office-pc is online", "build-box is online", "An agent asks to read your notes", "Yesterday: 41 calls, all answered"] as line (line)}
    <p class="line">{line}</p>
  {/each}
{/snippet}

<Story name="A customer" asChild>
  <AppNav {domains} path="/connections" session={customer} />
</Story>

<Story name="The operator, in the console" asChild>
  <AppNav {domains} path="/home" session={operator} />
</Story>

<Story name="Signed out" asChild>
  <AppNav {domains} path="/connections" session={{ signed_in: false, name: null, staff: false, operator: false, settings: false, permissions: [] }} />
</Story>

<Story name="On a phone (390 × 844)" asChild globals={phone} parameters={{ layout: "fullscreen" }}>
  <div class="frame">
    <AppNav {domains} path="/home" session={customer} page={phonePage} counts={{ asks: 1 }} />
    <main class="page" bind:this={phonePage}>{@render page()}</main>
  </div>
</Story>

<Story name="On a computer" asChild globals={computer} parameters={{ layout: "fullscreen" }}>
  <div class="frame">
    <AppNav {domains} path="/home" session={customer} page={computerPage} counts={{ asks: 1 }} />
    <main class="page" bind:this={computerPage}>{@render page()}</main>
  </div>
</Story>

<Story name="On a phone, the Go-to sheet open" asChild globals={phone} parameters={{ layout: "fullscreen" }}>
  <div class="frame">
    <AppNav {domains} path="/ops/calls" session={operator} goTo />
    <main class="page">{@render page()}</main>
  </div>
</Story>

<Story name="On a phone, searching the Go-to sheet" asChild globals={phone} parameters={{ layout: "fullscreen" }}>
  <div class="frame">
    <AppNav {domains} path="/home" session={customer} goTo query="conn" />
    <main class="page">{@render page()}</main>
  </div>
</Story>

<style>
  /* The app layout's frame, as (app)/+layout.svelte lays it out: the navigation beside the page on
     a computer; on a phone, over it, with the page's foot clear of the tab bar. */
  .frame {
    display: flex;
    flex-wrap: wrap;
    min-block-size: 100%;
    background: var(--cl-color-bg-page);
  }

  .page {
    flex: 999 1 60ch;
    min-inline-size: 0;
    padding: var(--cl-space-m);
  }

  .line {
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
  }

  @media (width <= 80ch) {
    .page {
      padding-block-end: calc(var(--cl-size-target) + var(--cl-space-m) + env(safe-area-inset-bottom));
    }
  }
</style>
