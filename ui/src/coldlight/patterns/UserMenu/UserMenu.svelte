<!-- UserMenu: who is signed in, as an avatar at the top right that opens their menu: which view they are in, in words and by the avatar's ring, their account, the other view their role allows (Cloud Admin, or back to their dashboard), and signing out. Its variants are in UserMenu.variants.ts. -->
<script lang="ts">
  import Popover from "../../primitives/Popover/Popover.svelte";
  import type { PopoverSide } from "../../primitives/Popover/Popover.variants.ts";
  import { initialsOf, meta, type UserMenuItem, type UserMenuView } from "./UserMenu.variants.ts";

  interface Props {
    name: string;
    role: string;
    label: string;
    closeLabel: string;
    items: UserMenuItem[];
    signOut?: { label: string; action: string };
    view?: UserMenuView;
    /** Which view they are in, in words (In Cloud Admin). */
    here?: string;
    /** Where the menu opens: over the avatar at the foot of a side menu. */
    side?: PopoverSide;
  }

  let { name, role, label, closeLabel, items, signOut, view = meta.variants.view.default, here, side = "below" }: Props = $props();

  const initials = $derived(initialsOf(name));
  // The avatar's name holds the initials it shows, after what it opens, so a person who says what
  // they see reaches it (label in name, WCAG 2.5.3): "Your menu, JE".
  const named = $derived(`${label}, ${initials}`);
  const switches = $derived(items.filter((item) => item.switch));
  const links = $derived(items.filter((item) => !item.switch));
</script>

<div class="menu" data-view={view}>
  <Popover label={named} title={name} {closeLabel} align="end" {side}>
    {#snippet trigger()}
      <span class="avatar" aria-hidden="true">{initials}</span>
    {/snippet}
    <p class="role">{role}</p>
    {#if here}<p class="here">{here}</p>{/if}
    {#if switches.length > 0}
      <ul class="list">
        {#each switches as item (item.href)}
          <li>
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the shell's own views, given by the shell -->
            <a class="item switch" href={item.href} data-sveltekit-reload>
              <span class="label">{item.label}</span>
              {#if item.detail}<span class="detail">{item.detail}</span>{/if}
            </a>
          </li>
        {/each}
      </ul>
    {/if}
    {#if links.length > 0}
      <ul class="list">
        {#each links as item (item.href)}
          <li>
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own pages, given by the shell -->
            <a class="item" href={item.href}>
              <span class="label">{item.label}</span>
              {#if item.detail}<span class="detail">{item.detail}</span>{/if}
            </a>
          </li>
        {/each}
      </ul>
    {/if}
    {#if signOut}
      <form class="out" method="post" action={signOut.action}>
        <button class="item" type="submit">{signOut.label}</button>
      </form>
    {/if}
  </Popover>
</div>

<style>
  .menu {
    display: inline-block;
  }

  /* The avatar: a flat disc in the accent, its ring the view's colour, a band of depth under it. */
  .avatar {
    display: inline-grid;
    place-items: center;
    inline-size: var(--cl-size-target);
    block-size: var(--cl-size-target);
    border: var(--cl-line-thick) solid var(--ring);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-accent-fill);
    color: var(--cl-color-accent-on-fill);
    font: var(--cl-type-label);
    box-shadow: var(--cl-elevation-rest);
  }

  .menu[data-view="customer"] {
    --ring: var(--cl-color-effect-spark);
  }

  .menu[data-view="admin"] {
    --ring: var(--cl-color-effect-glow);
  }

  .role {
    margin: 0 0 var(--cl-space-xs);
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .here {
    margin: 0 0 var(--cl-space-xs);
    font: var(--cl-type-label);
  }

  .list {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0 0 var(--cl-space-xs);
    padding: 0;
    list-style: none;
  }

  .item {
    display: grid;
    gap: var(--cl-space-3xs);
    inline-size: 100%;
    min-block-size: var(--cl-size-target);
    align-content: center;
    padding: var(--cl-space-2xs) var(--cl-space-xs);
    border: var(--cl-line-thin) solid transparent;
    border-radius: var(--cl-radius-m);
    background: transparent;
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
    text-align: start;
    text-decoration: none;
    cursor: pointer;
    transition:
      background-color var(--cl-duration-fast) var(--cl-easing-standard),
      translate var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .item:hover {
    background: var(--cl-color-bg-soft);
    translate: var(--cl-line-thick) 0;
  }

  /* The move to another view stands out: the accent's surface, a band of depth. */
  .switch {
    border-color: var(--cl-color-accent-fg);
    background: var(--cl-color-accent-subtle);
    box-shadow: var(--cl-elevation-rest);
  }

  .switch:hover {
    background: var(--cl-color-accent-subtle);
    box-shadow: var(--cl-elevation-lift);
  }

  .detail {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .out {
    margin: 0;
    padding-block-start: var(--cl-space-2xs);
    border-block-start: var(--cl-line-thin) solid var(--cl-color-border-default);
  }
</style>
