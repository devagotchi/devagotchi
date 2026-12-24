<!-- /cloud/settings/dns: reads the service's DNS through the generated client (DnsView), and where its domain lives (dns_domain_get, the "Your domain" card), again when the page is seen again (a record may have been changed at the provider meanwhile) and when the person asks, and sends a fix, watching it: each step the hub takes is shown as it comes (stream), then what changed, what was left and the records as the provider holds them after. A fix refused part-way keeps the steps it took and is read again, since the changes before it were made. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { stream } from "../../../../../api/stream.ts";
  import { dnsDomainGet, dnsFix, dnsGet, type DnsFix, type DnsFixed, type DnsStep } from "../../../../../api/generated/dns.ts";
  import { content } from "../../content.ts";
  import { dns as t } from "./content.ts";
  import DnsView from "./DnsView.svelte";
  import { MAY_HAVE_CHANGED, whenSeenAgain, type DnsScreenState, type DomainState } from "./state.ts";
  import { pageNav } from "../../../../page-nav.ts";

  let view = $state<DnsScreenState>({ kind: "loading" });
  let domain = $state<DomainState>({ kind: "loading" });
  const nav = pageNav();
  /** Counts what has been sent, so a re-read that set out before a fix never covers its answer. */
  let sent = 0;

  const now = () => Math.floor(Date.now() / 1000);
  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  /** Where the domain lives: read beside the records, so a slow registry never holds them up. */
  async function understand() {
    try {
      domain = { kind: "shown", answer: await call(dnsDomainGet, undefined) };
    } catch (error) {
      domain = { kind: "refused", error: asApiError(error) };
    }
  }

  async function load() {
    sent += 1;
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(dnsGet, undefined), at: now() };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  /** Reads again in place: what is shown stays until the answer comes, and a failure says how old
   * it is. Asked for by the person, it says it is checking, and a fix's result gives way to it. */
  async function reread(asked = false) {
    if (view.kind !== "shown" || view.busy) return;
    const at = sent;
    if (asked) view = { ...view, busy: "check", fixed: undefined, error: undefined, steps: undefined };
    try {
      const answer = await call(dnsGet, undefined);
      if (at === sent && view.kind === "shown") view = { ...view, answer, at: now(), busy: undefined, stale: undefined };
    } catch (error) {
      if (at === sent && view.kind === "shown") view = { ...view, busy: undefined, stale: asApiError(error) };
    }
  }

  /** Sends the fix the person confirmed and shows each step as the hub takes it, then what it
   * changed over the answer it came with. */
  async function fix(input: DnsFix) {
    if (view.kind !== "shown" || view.busy) return;
    sent += 1;
    const { answer, at } = view;
    let steps: DnsStep[] = [];
    view = { kind: "shown", answer, at, busy: "fix", steps };
    const took = (step: DnsStep) => {
      steps = [...steps, step];
      if (view.kind === "shown" && view.busy === "fix") view = { ...view, steps };
    };
    try {
      const fixed = await stream<DnsFix, DnsFixed, DnsStep>(dnsFix, input, took);
      view = { kind: "shown", answer: fixed.answer, at: now(), fixed, steps: fixed.steps };
    } catch (error) {
      const refused = asApiError(error);
      view = { kind: "shown", answer, at, error: refused, steps };
      if (MAY_HAVE_CHANGED.includes(refused.code)) void reread();
    }
  }

  const retry = () => (view.kind === "shown" ? reread(true) : load());

  onMount(() => {
    void load();
    void understand();
    return whenSeenAgain(() => void reread());
  });
</script>

<svelte:head>
  <title>{t.title} · {content.title}</title>
</svelte:head>

<DnsView {view} {domain} nav={nav()} onfix={(input) => void fix(input)} oncheck={() => void reread(true)} onretry={() => void retry()} />
