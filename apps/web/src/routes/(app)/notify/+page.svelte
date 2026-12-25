<!-- /notify: the person's notifications. Reads the hub (notify_push_get) and this browser (src/api/push.ts), and draws where this device is (NotifyView). Turning on asks the browser, which must follow the person's tap, then keeps the subscription on the hub (notify_push_subscribe); turning off drops it in the browser and on the hub (notify_push_unsubscribe); the test sends an approval that runs nothing (notify_push_test). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import { notifyPushGet, notifyPushSubscribe, notifyPushTest, notifyPushUnsubscribe } from "../../../api/generated/notify.ts";
  import { browser, positionOf, supportOf, turnOff, turnOn } from "../../../api/push.ts";
  import type { PushOptInOutcome } from "#coldlight/patterns/PushOptIn/PushOptIn.variants.ts";
  import { content } from "./content.ts";
  import NotifyView from "./NotifyView.svelte";
  import { deviceOf, type NotifyState } from "./state.ts";
  import { pageNav } from "../../page-nav.ts";

  let view = $state<NotifyState>({ kind: "loading" });
  const nav = pageNav();
  let busy = $state(false);
  let testing = $state(false);
  let outcome = $state<PushOptInOutcome | undefined>();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  /** A failure as the person reads it: the title for what was being done, the hub's words (or the browser's) under it. */
  function failed(doing: keyof typeof content.failed, error: unknown): PushOptInOutcome {
    const refusal = asApiError(error);
    return { kind: "failed", title: content.refusals[refusal.code] ?? content.failed[doing], message: refusal.message };
  }

  async function load() {
    try {
      const hub = await call(notifyPushGet, undefined);
      const device = browser();
      const support = supportOf(device);
      const position = support === "ready" && hub.available ? await positionOf(device) : undefined;
      view = { kind: "shown", device: deviceOf(hub, support, position), key: hub.public_key };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function change(on: boolean) {
    if (view.kind !== "shown" || !view.key) return;
    const key = view.key;
    busy = true;
    outcome = undefined;
    try {
      const device = browser();
      if (on) {
        const turned = await turnOn(device, key);
        if (turned.kind === "blocked") {
          const phones = view.device.kind === "off" || view.device.kind === "on" ? view.device.phones : 0;
          view = { ...view, device: { kind: "blocked", phones } };
          return;
        }
        const answer = await call(notifyPushSubscribe, { endpoint: turned.endpoint, keys: turned.keys });
        view = { ...view, device: { kind: "on", phones: answer.phones } };
      } else {
        const endpoint = await turnOff(device);
        const answer = endpoint ? await call(notifyPushUnsubscribe, { endpoint }) : await call(notifyPushGet, undefined);
        view = { ...view, device: { kind: "off", phones: answer.phones } };
      }
    } catch (error) {
      outcome = failed(on ? "on" : "off", error);
    } finally {
      busy = false;
    }
  }

  async function test() {
    testing = true;
    outcome = undefined;
    try {
      const sent = await call(notifyPushTest, undefined);
      outcome = { kind: "tested", phones: sent.phones };
    } catch (error) {
      outcome = failed("test", error);
    } finally {
      testing = false;
    }
  }

  async function retry() {
    view = { kind: "loading" };
    await load();
  }

  function page(path: string) {
    window.location.assign(path);
  }

  onMount(() => {
    void load();
  });
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<NotifyView {view} nav={nav()} {busy} {testing} {outcome} onchange={change} ontest={test} onretry={retry} onpage={page} />
