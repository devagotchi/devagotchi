<!-- /cloud/settings/database: reads the database (database_get) and what its vault keeps (database_vault_get) through the generated client, each on its own so one slow or refused read never holds the other, and draws both (DatabaseView); "Try again" reads both again. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { databaseGet, databaseVaultGet } from "../../../../../api/generated/database.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "../../content.ts";
  import { database as t } from "./content.ts";
  import DatabaseView from "./DatabaseView.svelte";
  import type { DatabaseState, VaultState } from "./state.ts";

  let view = $state<DatabaseState>({ kind: "loading" });
  let vault = $state<VaultState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function loadDatabase() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(databaseGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function loadVault() {
    vault = { kind: "loading" };
    try {
      vault = { kind: "shown", answer: await call(databaseVaultGet, undefined) };
    } catch (error) {
      vault = { kind: "refused", error: asApiError(error) };
    }
  }

  const load = () => {
    void loadDatabase();
    void loadVault();
  };

  onMount(load);
</script>

<svelte:head>
  <title>{t.title} · {content.title}</title>
</svelte:head>

<DatabaseView {view} {vault} nav={nav()} onretry={load} />
