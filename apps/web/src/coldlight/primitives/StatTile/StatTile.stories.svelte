<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Button from "../Button/Button.svelte";
  import StatTile from "./StatTile.svelte";
  import { meta } from "./StatTile.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/StatTile",
    component: StatTile,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const sizes = Object.keys(meta.variants.size.values) as Array<keyof typeof meta.variants.size.values>;
  const daily = [3, 5, 4, 6, 8, 7, 9, 6, 10, 12, 11, 14, 13, 16];
  const failures = [2, 1, 3, 2, 4, 6, 5, 8, 7, 9];
</script>

<Story name="Every size" asChild>
  <div class="row">
    {#each sizes as size (size)}
      <StatTile
        {size}
        label="Sign-ups this week ({size})"
        value={42}
        change={{ direction: "up", text: "Up 12% on the week before" }}
        spark={{ values: daily, label: "Sign-ups per day", valueText: "16 today" }}
        href="#sign-ups"
        linkLabel="See every sign-up"
      />
    {/each}
  </div>
</Story>

<Story name="How a change reads" asChild>
  <div class="row">
    <StatTile label="Sign-ups this week" value={42} change={{ direction: "up", text: "Up 12% on the week before" }} />
    <StatTile label="Failed calls today" value={9} upIs="bad" change={{ direction: "up", text: "Up 4 on yesterday" }} />
    <StatTile label="Revenue this month" value="$4,210" change={{ direction: "down", text: "Down 3% on last month" }} />
    <StatTile label="Failed calls this week" value={31} upIs="bad" change={{ direction: "down", text: "Down 18% on the week before" }} />
    <StatTile label="Customers" value={128} change={{ direction: "flat", text: "The same as last week" }} />
    <StatTile label="Calls today" value={1240} upIs="neutral" change={{ direction: "up", text: "Up 6% on yesterday" }} />
  </div>
</Story>

<Story name="With its shape over time" asChild>
  <div class="row">
    <StatTile label="Sign-ups this month" value={186} spark={{ values: daily, label: "Sign-ups per day", valueText: "16 today", tone: "live" }} />
    <StatTile label="Failed calls" value={9} upIs="bad" change={{ direction: "up", text: "Up 4 on yesterday" }} spark={{ values: failures, label: "Failed calls per day", valueText: "9 today", tone: "danger" }} />
  </div>
</Story>

<Story name="The one figure a screen is about" asChild>
  <StatTile
    size="hero"
    label="Paying customers"
    value={64}
    change={{ direction: "up", text: "Up 8 on last month" }}
    spark={{ values: [30, 34, 37, 41, 44, 48, 52, 55, 58, 60, 62, 64], label: "Paying customers by month", valueText: "64 this month" }}
    href="#customers"
    linkLabel="See every paying customer"
  />
</Story>

<Story name="Loading" asChild>
  <div class="row">
    {#each sizes as size (size)}
      <StatTile {size} label="Sign-ups this week" state="loading" message="Reading sign-ups" spark={{ values: [], label: "", valueText: "" }} />
    {/each}
  </div>
</Story>

<Story name="Empty" asChild>
  <div class="row">
    <StatTile label="Sign-ups this week" state="empty" message="No sign-ups yet. They show here as people make accounts." />
    <StatTile label="Revenue this month" state="empty" message="No payments yet: connect a payment provider in Settings." href="#providers" linkLabel="Connect a provider" />
  </div>
</Story>

<Story name="Could not be read" asChild>
  <div class="row">
    <StatTile label="Revenue this month" state="error" message="The payment provider did not answer.">
      {#snippet action()}
        <Button>Try again</Button>
      {/snippet}
    </StatTile>
  </div>
</Story>

<Story name="A dashboard row on a phone" asChild>
  <div class="phone">
    <StatTile size="compact" label="Sign-ups" value={42} change={{ direction: "up", text: "Up 12%" }} href="#a" linkLabel="See all" />
    <StatTile size="compact" label="Waiting" value={7} upIs="bad" change={{ direction: "up", text: "Up 3" }} href="#b" linkLabel="Let them in" />
    <StatTile size="compact" label="Paid" value={64} change={{ direction: "up", text: "Up 8" }} href="#c" linkLabel="See all" />
    <StatTile size="compact" label="Failures" value={9} upIs="bad" change={{ direction: "down", text: "Down 2" }} href="#d" linkLabel="See all" />
  </div>
</Story>

<Story name="Right to left" asChild>
  <div class="row" dir="rtl" lang="ar">
    <StatTile
      label="التسجيلات هذا الأسبوع"
      value={42}
      change={{ direction: "up", text: "ارتفاع 12% عن الأسبوع السابق" }}
      spark={{ values: daily, label: "التسجيلات يوميًا", valueText: "16 اليوم" }}
      href="#rtl"
      linkLabel="كل التسجيلات"
    />
    <StatTile label="المكالمات الفاشلة" value={9} upIs="bad" change={{ direction: "down", text: "انخفاض 2" }} />
  </div>
</Story>

<style>
  .row {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 26ch), 1fr));
    gap: var(--cl-space-s);
  }

  .phone {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--cl-space-xs);
    max-inline-size: 40ch;
  }
</style>
