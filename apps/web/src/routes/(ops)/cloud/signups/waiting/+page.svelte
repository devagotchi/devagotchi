<!-- /cloud/signups/waiting: reads the operator console through the generated client, lets a waiting person in and sets who gets in (WaitingView); each change answers with the console as it now stands. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { tenancyAdmit, tenancyConsoleGet, tenancySignUpSet, type ConsoleAnswer } from "../../../../../api/generated/tenancy.ts";
  import { access } from "../../../../access.svelte.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { opens } from "../../../section.ts";
  import { sections } from "../../../sections.ts";
  import { content } from "../../content.ts";
  import type { ConsoleState } from "../../state.ts";
  import WaitingView from "./WaitingView.svelte";

  let view = $state<ConsoleState>({ kind: "loading" });
  const nav = pageNav();
  const answer = access();
  // The rule is a flag too: the way to it, when the one answer opens Settings › Flags to them.
  const flags = $derived(opens(sections, content.paths.signUpFlag.split("#")[0] ?? "", answer?.answer));

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", console: await call(tenancyConsoleGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function change(busy: string, send: () => Promise<ConsoleAnswer>) {
    if (view.kind !== "shown" || view.busy) return;
    const console = view.console;
    view = { kind: "shown", console, busy };
    try {
      view = { kind: "shown", console: await send() };
    } catch (error) {
      view = { kind: "shown", console, error: asApiError(error) };
    }
  }

  const admitted = (tenant: string) => change(tenant, () => call(tenancyAdmit, { tenants: [tenant], plan: null }));
  const signedUp = (mode: string) => change("sign-up", () => call(tenancySignUpSet, { mode }));

  // A refusal's `next` may be a page of the hub's own (its account page): the browser goes there.
  function next(path: string) {
    window.location.assign(path);
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.signups.title} · {content.title}</title>
</svelte:head>

<WaitingView {view} nav={nav()} onadmit={admitted} onsignup={signedUp} onretry={load} onnext={next} {flags} />
