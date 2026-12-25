<!-- DeployPage: the deploy view's loading and acting, in a chat's frame or on this computer's page (src/api/deploy.ts), around DeployView, which draws. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { chat, page, place, type Transport } from "../../api/deploy.ts";
  import type { Act } from "../../api/generated/deploy.ts";
  import DeployView from "./DeployView.svelte";
  import type { DeployState, Refused } from "./state.ts";

  const where = place(window);
  const transport: Transport = where === "chat" ? chat(window) : page(window);

  let view = $state<DeployState>(where === "chat" ? { kind: "waiting" } : { kind: "loading" });
  let busy = $state<Act | undefined>();
  let saving = $state<string | undefined>();
  let refused = $state<Refused | undefined>();
  let now = $state(Date.now());

  onMount(() => {
    const clock = setInterval(() => (now = Date.now()), 1000);
    const end = transport.start({
      run: (run) => (view = { kind: "ready", run, live: view.kind === "ready" ? view.live : true }),
      live: (live) => {
        if (view.kind === "ready") view = { ...view, live };
      },
      lost: (message) => (view = { kind: "lost", message }),
    });
    return () => {
      clearInterval(clock);
      end();
    };
  });

  async function act(action: Act, step?: string) {
    if (view.kind !== "ready") return;
    busy = action;
    refused = undefined;
    const acted = await transport.act(view.run.run, action, step);
    busy = undefined;
    if (acted.ok) view = { kind: "ready", run: acted.run, live: view.kind === "ready" ? view.live : true };
    else refused = { code: acted.code, message: acted.message, next: acted.next };
  }

  // A secret the run asks for, into the vault on this computer: the value is sent once, to this
  // page's own address, and kept nowhere here.
  async function save(reference: string, value: string) {
    if (view.kind !== "ready") return;
    saving = reference;
    refused = undefined;
    const saved = await transport.saveSecret(view.run.run, reference, value);
    saving = undefined;
    if (saved.ok) view = { kind: "ready", run: saved.run, live: view.kind === "ready" ? view.live : true };
    else refused = { code: saved.code, message: saved.message, next: saved.next };
  }
</script>

<DeployView {view} {now} {busy} {refused} place={where} onact={act} onopen={where === "chat" ? (url) => transport.open(url) : undefined} {saving} onsave={save} />
