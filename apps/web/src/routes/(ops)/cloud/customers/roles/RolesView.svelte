<!-- RolesView: Customers' Roles, every role (built in, and the service's own) with what it lets a person do in plain words, grouped by area; for someone with roles:manage, a role of the service's own made, changed, or deleted once nobody holds it. A permission past the person's own is shown but cannot be ticked. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { RoleView } from "../../../../../api/generated/authz.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Checkbox from "#coldlight/primitives/Checkbox/Checkbox.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import type { RoleDraft, RolesState } from "./state.ts";

  interface Props {
    view: RolesState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Makes a role of the service's own. */
    onmake?: (draft: RoleDraft) => void;
    /** Changes the role `id`. */
    onedit?: (id: string, draft: RoleDraft) => void;
    /** Deletes the role `id`. */
    ondelete?: (id: string) => void;
    /** Reads the roles again. */
    onretry?: () => void;
    /** Goes to a page a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, nav, onmake, onedit, ondelete, onretry, onnext }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view : undefined);
  const canChange = $derived(shown?.roles.can_change ?? false);
  const yours = $derived(new Set(shown?.roles.yours ?? []));

  /** The editor: open for a new role (`id` undefined) or for one to change. */
  let editorOpen = $state(false);
  let editing = $state<RoleView | undefined>(undefined);
  let name = $state("");
  let about = $state("");
  let chosen = $state<string[]>([]);
  let missing = $state(false);

  /** The delete confirmation, for one role. */
  let confirmOpen = $state(false);
  let deleting = $state<RoleView | undefined>(undefined);

  function open(role?: RoleView) {
    editing = role;
    name = role?.name ?? "";
    about = role?.description ?? "";
    chosen = [...(role?.permissions ?? [])];
    missing = false;
    editorOpen = true;
  }

  function tick(permission: string, on: boolean) {
    chosen = on ? [...chosen, permission] : chosen.filter((each) => each !== permission);
  }

  function save(event: SubmitEvent) {
    event.preventDefault();
    if (chosen.length === 0) {
      missing = true;
      return;
    }
    const draft = { name: name.trim(), description: about.trim(), permissions: chosen };
    if (editing) onedit?.(editing.id, draft);
    else onmake?.(draft);
    editorOpen = false;
  }

  function askDelete(role: RoleView) {
    deleting = role;
    confirmOpen = true;
  }

  function confirmDelete() {
    if (deleting) ondelete?.(deleting.id);
    confirmOpen = false;
  }

  /** The areas a role holds anything in, each with the plain words of what it holds there. */
  function heldBy(role: RoleView) {
    return (shown?.roles.areas ?? [])
      .map((area) => ({ ...area, permissions: area.permissions.filter((permission) => role.permissions.includes(permission.id)) }))
      .filter((area) => area.permissions.length > 0);
  }
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={t.refusals[error.code]?.title ?? title} live>
    {error.message}
    {#snippet next()}
      {#if error.next?.startsWith("/") && error.next !== t.paths.roles}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>{t.refusals[error.code]?.action ?? t.goNext}</Button>
      {:else if onretry}
        <Button onclick={onretry}>{t.refusals[error.code]?.action ?? t.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet status()}
  {#if shown}<Badge>{t.count(shown.roles.roles.length)}</Badge>{/if}
{/snippet}

{#snippet action()}
  {#if canChange}
    <Button tone="accent" emphasis="solid" busy={shown?.busy === "make"} onclick={() => open()}>{shown?.busy === "make" ? t.editor.saving : t.make}</Button>
  {/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status} {action} helpLabel={t.how} {help}>
  {#if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, t.refusedTitle)}
  {:else}
    {#if view.error}
      {@render refusal(view.error, t.changeRefused)}
    {:else if view.done}
      <Notice tone="success" title={t.done[view.done]} live />
    {/if}
    {#if !view.roles.can_change}
      <Notice tone="info" title={t.viewOnly.title}>{t.viewOnly.body}</Notice>
    {/if}
    <ul class="roles" aria-label={t.title}>
      {#each view.roles.roles as role (role.id)}
        <li>
          <Card title={role.name} description={role.description || undefined} headingLevel={2}>
            {#snippet actions()}
              {#if canChange && !role.builtin}
                <Button emphasis="quiet" aria-label={t.editLabel(role.name)} busy={view.busy === role.id} onclick={() => open(role)}>{t.edit}</Button>
                <Button tone="danger" emphasis="quiet" aria-label={t.removeLabel(role.name)} disabled={role.holders > 0} onclick={() => askDelete(role)}>{t.remove}</Button>
              {/if}
            {/snippet}
            <p class="facts">
              <Badge tone={role.builtin ? "neutral" : "accent"}>{role.builtin ? t.builtin : t.own}</Badge>
              <span>{t.holders(role.holders)}</span>
            </p>
            {#if canChange && !role.builtin && role.holders > 0}
              <p class="note">{t.held}</p>
            {/if}
            {#if role.permissions.length === 0}
              <p class="note">{t.none}</p>
            {:else}
              <Disclosure label={t.editor.permissions} detail={`${role.permissions.length}`}>
                {#each heldBy(role) as area (area.id)}
                  <h3 class="area">{area.label}</h3>
                  <ul class="allows">
                    {#each area.permissions as permission (permission.id)}
                      <li>{permission.label} <code>{permission.id}</code></li>
                    {/each}
                  </ul>
                {/each}
              </Disclosure>
            {/if}
          </Card>
        </li>
      {/each}
    </ul>
  {/if}
</PageShell>

<Dialog bind:open={editorOpen} title={editing ? t.editor.editTitle(editing.name) : t.editor.makeTitle} description={t.editor.description} closeLabel={t.editor.close} onclose={() => (editing = undefined)}>
  <form class="form" id="role-form" onsubmit={save}>
    <Field label={t.editor.name} hint={t.editor.nameHint} bind:value={name} required maxlength={60} autocomplete="off" />
    <Field label={t.editor.about} hint={t.editor.aboutHint} bind:value={about} maxlength={300} autocomplete="off" />
    {#each shown?.roles.areas ?? [] as area (area.id)}
      {@const offered = area.permissions.filter((permission) => permission.offered)}
      {#if offered.length > 0}
        <fieldset class="area-choice">
          <legend>{area.label}</legend>
          {#each offered as permission (permission.id)}
            <Checkbox
              label={permission.label}
              hint={yours.has(permission.id) ? permission.id : `${permission.id}. ${t.editor.notYours}`}
              checked={chosen.includes(permission.id)}
              disabled={!yours.has(permission.id) && !chosen.includes(permission.id)}
              onchange={(on) => tick(permission.id, on)}
            />
          {/each}
        </fieldset>
      {/if}
    {/each}
    {#if missing}
      <Notice tone="danger" title={t.editor.needsOne} live />
    {/if}
  </form>
  {#snippet actions()}
    <Button onclick={() => (editorOpen = false)}>{t.editor.cancel}</Button>
    <Button type="submit" tone="accent" emphasis="solid" form="role-form">{t.editor.save}</Button>
  {/snippet}
</Dialog>

<Dialog bind:open={confirmOpen} tone="danger" title={deleting ? t.confirm.title(deleting.name) : ""} closeLabel={t.confirm.close} onclose={() => (deleting = undefined)}>
  <p class="note">{t.confirm.body}</p>
  {#snippet actions()}
    <Button onclick={() => (confirmOpen = false)}>{t.confirm.cancel}</Button>
    <Button tone="danger" emphasis="solid" onclick={confirmDelete}>{t.confirm.yes}</Button>
  {/snippet}
</Dialog>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .roles {
    display: grid;
    gap: var(--cl-space-s);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .facts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
    margin: 0 0 var(--cl-space-xs);
    font: var(--cl-type-small);
  }

  .area {
    margin: var(--cl-space-xs) 0 var(--cl-space-3xs);
    font: var(--cl-type-label);
  }

  .allows {
    margin: 0;
    padding-inline-start: var(--cl-space-m);
    font: var(--cl-type-small);
  }

  .allows code {
    font: var(--cl-type-code);
    color: var(--cl-color-fg-muted);
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
  }

  .area-choice {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
    padding: 0;
    border: 0;
  }

  .area-choice legend {
    margin-bottom: var(--cl-space-2xs);
    font: var(--cl-type-label);
  }
</style>
