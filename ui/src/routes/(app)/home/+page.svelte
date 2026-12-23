<!-- /home: the person's dashboard. Who they are is the one answer (the root layout's, ADR 0027 point 2); reads their machines, what their AI did, the AI apps they connected and, while `notify.push` is on for them, whether they are told on a phone, through the generated client, then again every few seconds while the tab is shown, so a call shows up as it happens (HomeView). The guide's catalog of AI clients is read when it first opens. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, CALL_REFUSALS, call } from "../../../api/call.ts";
  import { connectorsList } from "../../../api/generated/client-catalog.ts";
  import {
    identityAppsList,
    identityProfileGet,
    identityPropagationGet,
    identityPropagationSet,
  } from "../../../api/generated/identity.ts";
  import { asksList } from "../../../api/generated/input.ts";
  import { machinesApprove, machinesList } from "../../../api/generated/machines.ts";
  import { notifyPushGet } from "../../../api/generated/notify.ts";
  import { opsTokensGet } from "../../../api/generated/ops.ts";
  import { content } from "./content.ts";
  import HomeView from "./HomeView.svelte";
  import type { CatalogState, HomeState } from "./state.ts";
  import { pageNav } from "../../page-nav.ts";
  import { access, on } from "../../access.svelte.ts";

  /** How often the dashboard is read again while it is shown. */
  const EVERY_MS = 5_000;

  let view = $state<HomeState>({ kind: "loading" });
  const answer = access();
  const session = $derived(answer?.answer);
  // The dashboard shows who they are as the one answer says it now.
  const shown = $derived<HomeState>(view.kind === "shown" && session ? { ...view, dashboard: { ...view.dashboard, session } } : view);
  const nav = pageNav();
  let catalog = $state<CatalogState>({ kind: "closed" });
  let now = $state(Date.now());

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    const me = session;
    // The root layout reads who they are; Home waits for it.
    if (!me) return;
    try {
      const [machines, activity, apps, asks, profile, push, propagation] = await Promise.all([
        call(machinesList, undefined),
        call(opsTokensGet, { hours: 24 }),
        call(identityAppsList, undefined),
        call(asksList, undefined),
        call(identityProfileGet, undefined).catch(() => undefined),
        // Phone notifications only while their release flag is on for this person.
        on(me, "notify.push") ? call(notifyPushGet, undefined).catch(() => undefined) : Promise.resolve(undefined),
        call(identityPropagationGet, undefined).catch(() => undefined),
      ]);
      now = Date.now();
      view = { kind: "shown", dashboard: { session: me, machines, activity, apps, asks, profile, push, propagation }, at: now };
    } catch (error) {
      // A dashboard already shown stays while one reading fails; the first reading shows why.
      if (view.kind !== "shown") view = { kind: "refused", error: asApiError(error) };
    }
  }

  // Back to loading: the one answer is read again when it failed, and the dashboard after it.
  function retry() {
    view = { kind: "loading" };
    if (answer?.failed) void answer.load();
  }

  async function guide() {
    if (catalog.kind === "shown" || catalog.kind === "loading") return;
    catalog = { kind: "loading" };
    try {
      catalog = { kind: "shown", catalog: await call(connectorsList, undefined) };
    } catch (error) {
      catalog = { kind: "refused", error: asApiError(error) };
    }
  }

  let approving = $state(false);
  let approveError = $state<ApiError | undefined>();

  async function approve(code: string) {
    approving = true;
    approveError = undefined;
    try {
      await call(machinesApprove, { code });
      await load();
    } catch (error) {
      approveError = asApiError(error);
    } finally {
      approving = false;
    }
  }

  let answering = $state(false);

  async function propagate(answer: "yes" | "no") {
    answering = true;
    try {
      const propagation = await call(identityPropagationSet, { answer });
      if (view.kind === "shown") view = { ...view, dashboard: { ...view.dashboard, propagation } };
    } catch {
      // The offer stays as it was: asking again is the next reading's.
    } finally {
      answering = false;
    }
  }

  function page(path: string) {
    window.location.assign(path);
  }

  // Read once the one answer is in, and say so when it could not be read.
  $effect(() => {
    if (view.kind !== "loading") return;
    if (session) void load();
    else if (answer?.failed) view = { kind: "refused", error: new ApiError(CALL_REFUSALS.unreachable, "", undefined, 0) };
  });

  onMount(() => {
    const timer = window.setInterval(() => {
      if (document.visibilityState === "visible" && view.kind === "shown") void load();
    }, EVERY_MS);
    return () => window.clearInterval(timer);
  });
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<HomeView view={shown} nav={nav()} {catalog} {now} {approving} {approveError} {answering} onpropagate={propagate} onapprove={approve} onguide={guide} onretry={retry} onpage={page} />
