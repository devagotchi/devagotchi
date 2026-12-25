<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Badge from "../Badge/Badge.svelte";
  import Button from "../Button/Button.svelte";
  import Sheet from "../Sheet/Sheet.svelte";
  import DataTable from "./DataTable.svelte";
  import { meta, type DataChip, type DataColumn, type DataTableView, type DataTableWords, type SavedView } from "./DataTable.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/DataTable",
    component: DataTable,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  interface Customer {
    tenant: string;
    plan: "Free" | "Pro" | "Team";
    waiting: boolean;
    comped: boolean;
    source: string;
    joined: string;
    calls: number;
  }

  const names = ["acme", "globex", "initech", "umbrella", "hooli", "stark", "wayne", "tyrell", "cyberdyne", "soylent", "wonka", "zoë-labs"];
  const sources = ["A search", "A friend's link", "The launch post", "A newsletter", "Typed the address"];
  const customers: Customer[] = Array.from({ length: 58 }, (_, i) => ({
    tenant: `${names[i % names.length]}${i >= names.length ? `-${Math.floor(i / names.length) + 1}` : ""}`,
    plan: (["Free", "Pro", "Team", "Free", "Pro"] as const)[i % 5] ?? "Free",
    waiting: i % 7 === 3,
    comped: i % 11 === 4,
    source: sources[i % sources.length] ?? "",
    joined: `2026-${String(12 - (i % 3)).padStart(2, "0")}-${String(1 + ((i * 5) % 27)).padStart(2, "0")}`,
    calls: (i * 7919) % 15000,
  }));

  const words: DataTableWords = {
    search: "Search customers",
    searchHint: "By name, plan or where they came from.",
    chips: "Show only",
    clear: "Clear the search and filters",
    noMatch: "No customer matches the search and filters.",
    results: (shown, total) => (shown === total ? `${total} customers` : `${shown} of ${total} customers`),
    page: (from, to, total) => `${from} to ${to} of ${total}`,
    pages: "Pages",
    previous: "Previous",
    next: "Next",
    selectAll: "Choose every customer on this page",
    selected: (count) => `${count} chosen`,
    clearSelection: "Clear the choice",
    view: "View",
    custom: "This view",
    save: "Save this view",
    loading: "Reading customers",
  };

  const chips: Array<DataChip<Customer>> = [
    { key: "waiting", label: "Waiting", test: (c) => c.waiting },
    { key: "free", label: "Free", group: "plan", test: (c) => c.plan === "Free" },
    { key: "pro", label: "Pro", group: "plan", test: (c) => c.plan === "Pro" },
    { key: "team", label: "Team", group: "plan", test: (c) => c.plan === "Team" },
    { key: "comped", label: "Comped", test: (c) => c.comped },
  ];

  const savedViews: SavedView[] = [
    { id: "all", label: "Every customer", view: { query: "", chips: [], sort: null } },
    { id: "waiting", label: "Waiting to be let in", view: { query: "", chips: ["waiting"], sort: { key: "joined", direction: "ascending" } } },
    { id: "busiest", label: "Paying, busiest first", view: { query: "", chips: ["pro", "team"], sort: { key: "calls", direction: "descending" } } },
  ];
</script>

<script lang="ts">
  const columns: Array<DataColumn<Customer>> = [
    { key: "tenant", label: "Customer", value: (c) => c.tenant, primary: true },
    { key: "plan", label: "Plan", value: (c) => c.plan, render: planCell },
    { key: "state", label: "State", value: (c) => (c.waiting ? "Waiting" : "In"), render: stateCell, sort: false },
    { key: "source", label: "Came from", value: (c) => c.source },
    { key: "joined", label: "Signed up", value: (c) => c.joined },
    { key: "calls", label: "Calls this month", value: (c) => c.calls, text: (c) => c.calls.toLocaleString("en"), align: "end", search: false },
  ];

  let open = $state<Customer | undefined>();
  let sheetOpen = $state(false);
  let view = $state<DataTableView>({ query: "", chips: [], sort: null });
  let views = $state<SavedView[]>([...savedViews]);
  let chosen = $state<string[]>(["globex", "hooli", "wonka"]);

  function show(customer: Customer) {
    open = customer;
    sheetOpen = true;
  }
</script>

{#snippet planCell(c: Customer)}
  <span class="plan">{c.plan}{#if c.comped}<Badge tone="accent">Comped</Badge>{/if}</span>
{/snippet}

{#snippet stateCell(c: Customer)}
  {#if c.waiting}<Badge tone="pending">Waiting</Badge>{:else}<Badge tone="success">In</Badge>{/if}
{/snippet}

{#snippet bulk(keys: string[])}
  <Button tone="accent" emphasis="solid">Let {keys.length} in</Button>
  <Button>Change plan</Button>
{/snippet}

{#snippet noCustomers()}
  <span class="teach">No customers yet. They appear here as people sign up; open sign-ups in Settings to let them in.</span>
{/snippet}

<Story name="Search chips sort and pages" asChild>
  <DataTable caption="Customers" {columns} rows={customers} rowKey={(c) => c.tenant} {words} {chips} onopen={show} />
  <Sheet bind:open={sheetOpen} side="end" title={open?.tenant ?? ""} description={open ? `On ${open.plan} since ${open.joined}.` : undefined} closeLabel="Close">
    {#if open}
      <dl class="facts">
        <div><dt>Came from</dt><dd>{open.source}</dd></div>
        <div><dt>Calls this month</dt><dd>{open.calls.toLocaleString("en")}</dd></div>
      </dl>
    {/if}
  </Sheet>
</Story>

<Story name="Chosen rows and what to do with them" asChild>
  <DataTable caption="Customers" {columns} rows={customers} rowKey={(c) => c.tenant} {words} {chips} selectable bind:selected={chosen} selectLabel={(c) => `Choose ${c.tenant}`} {bulk} onopen={show} />
</Story>

<Story name="Saved views kept by the caller" asChild>
  <DataTable
    caption="Customers"
    {columns}
    rows={customers}
    rowKey={(c) => c.tenant}
    {words}
    {chips}
    bind:view
    {views}
    onsave={(saved) => (views = [...views, { id: `mine-${views.length}`, label: `My view ${views.length - 2}`, view: saved }])}
  />
</Story>

<Story name="A view given by the caller" asChild>
  <DataTable caption="Customers" {columns} rows={customers} rowKey={(c) => c.tenant} {words} {chips} view={savedViews[2]?.view} views={savedViews} />
</Story>

<Story name="Loading" asChild>
  <DataTable caption="Customers" {columns} rows={[] as Customer[]} rowKey={(c) => c.tenant} {words} {chips} state="loading" selectable selectLabel={(c) => `Choose ${c.tenant}`} />
</Story>

<Story name="Empty" asChild>
  <DataTable caption="Customers" {columns} rows={[] as Customer[]} rowKey={(c) => c.tenant} {words} {chips} empty={noCustomers} />
</Story>

<Story name="Nothing matches" asChild>
  <DataTable caption="Customers" {columns} rows={customers} rowKey={(c) => c.tenant} {words} {chips} view={{ query: "nobody", chips: ["waiting"], sort: null }} />
</Story>

<Story name="On a phone the rows are cards" asChild>
  <div class="phone">
    <DataTable caption="Customers" {columns} rows={customers} rowKey={(c) => c.tenant} {words} {chips} selectable bind:selected={chosen} selectLabel={(c) => `Choose ${c.tenant}`} {bulk} onopen={show} pageSize={8} />
  </div>
</Story>

<Story name="Right to left" asChild>
  <div dir="rtl" lang="ar">
    <DataTable
      caption="العملاء"
      columns={[
        { key: "tenant", label: "العميل", value: (c: Customer) => c.tenant, primary: true },
        { key: "plan", label: "الخطة", value: (c: Customer) => c.plan },
        { key: "calls", label: "المكالمات", value: (c: Customer) => c.calls, align: "end" },
      ]}
      rows={customers}
      rowKey={(c) => c.tenant}
      words={{
        ...words,
        search: "ابحث في العملاء",
        searchHint: undefined,
        results: (shown, total) => `${shown} من ${total}`,
        page: (from, to, total) => `${from} إلى ${to} من ${total}`,
        previous: "السابق",
        next: "التالي",
      }}
      pageSize={10}
      onopen={show}
    />
  </div>
</Story>

<style>
  .plan {
    display: inline-flex;
    align-items: center;
    gap: var(--cl-space-2xs);
  }

  .teach {
    color: var(--cl-color-fg-muted);
  }

  .phone {
    max-inline-size: 40ch;
  }

  .facts {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
  }

  .facts div {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .facts dt {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .facts dd {
    margin: 0;
  }
</style>
