<!-- /cloud/settings/email: reads how mail goes and the domain's records through the generated client (EmailView), each on its own so a slow DNS lookup never holds the rest; sends a save (proven by the provider before anything is kept), a test to an address typed there, and the records to set through the DNS provider in use. A save reads the records again, since another provider needs other records. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import {
    notifyMailGet,
    notifyMailRecordsGet,
    notifyMailRecordsSet,
    notifyMailSave,
    notifyMailTest,
    type MailSave,
  } from "../../../../../api/generated/notify.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "../../content.ts";
  import { email as t } from "./content.ts";
  import EmailView from "./EmailView.svelte";
  import type { EmailState, RecordsState } from "./state.ts";

  let view = $state<EmailState>({ kind: "loading" });
  let records = $state<RecordsState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(notifyMailGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function loadRecords() {
    if (records.kind !== "shown") records = { kind: "loading" };
    try {
      records = { kind: "shown", answer: await call(notifyMailRecordsGet, undefined) };
    } catch (error) {
      records = { kind: "refused", error: asApiError(error) };
    }
  }

  async function save(input: MailSave) {
    if (view.kind !== "shown" || view.busy) return;
    const answer = view.answer;
    view = { kind: "shown", answer, busy: "save" };
    try {
      const saved = await call(notifyMailSave, input);
      view = { kind: "shown", answer: saved.answer, saved: saved.message };
      void loadRecords();
    } catch (error) {
      view = { kind: "shown", answer, error: asApiError(error) };
    }
  }

  async function test(to: string) {
    if (view.kind !== "shown" || view.busy) return;
    const answer = view.answer;
    view = { kind: "shown", answer, busy: "test" };
    try {
      const tested = await call(notifyMailTest, { to });
      // The log shows the test too: read again for it, keeping its outcome on screen.
      const fresh = await call(notifyMailGet, undefined).catch(() => answer);
      view = { kind: "shown", answer: fresh, tested };
    } catch (error) {
      view = { kind: "shown", answer, error: asApiError(error) };
    }
  }

  async function set(keys: string[]) {
    if (records.kind !== "shown" || records.busy) return;
    const answer = records.answer;
    records = { kind: "shown", answer, busy: true };
    try {
      const done = await call(notifyMailRecordsSet, { keys });
      records = { kind: "shown", answer: done.answer, changed: done.changed };
    } catch (error) {
      records = { kind: "shown", answer, error: asApiError(error) };
    }
  }

  onMount(() => {
    void load();
    void loadRecords();
  });
</script>

<svelte:head>
  <title>{t.title} · {content.title}</title>
</svelte:head>

<EmailView
  {view}
  {records}
  nav={nav()}
  onsave={(input) => void save(input)}
  ontest={(to) => void test(to)}
  onset={(keys) => void set(keys)}
  oncheck={() => void loadRecords()}
  onretry={() => void load()}
/>
