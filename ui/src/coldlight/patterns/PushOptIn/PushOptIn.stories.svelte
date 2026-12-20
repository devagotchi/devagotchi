<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import PushOptIn from "./PushOptIn.svelte";
  import { meta, type PushOptInWords } from "./PushOptIn.variants.ts";

  const { Story } = defineMeta({
    title: "Patterns/PushOptIn",
    component: PushOptIn,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const words: PushOptInWords = {
    label: "Notify this device",
    checking: "Checking this device…",
    hintOn: (n) => `On: approvals and machines going offline arrive here, even with the app closed. ${n} of your devices get them.`,
    hintOff: (n) => (n === 0 ? "Off: turn it on to hear when your AI waits on you." : `Off here. ${n} of your devices get them.`),
    cannot: {
      hub: { title: "This hub sends no notifications", body: "Ask the hub's operator to set up push." },
      browser: { title: "This browser cannot get notifications", body: "Open this page in a current browser." },
      "home-screen": { title: "Add this app to your Home Screen first", body: "Tap Share, then Add to Home Screen, then open it from there." },
    },
    blocked: { title: "Notifications are blocked for this site", body: "Allow them in the browser's site settings, then reload." },
    test: "Send a test approval",
    tested: (n) => ({ title: `Sent to ${n} devices`, body: "Answer it on your phone." }),
  };
</script>

<Story name="Off" args={{ state: { kind: "off", phones: 0 }, words }} />
<Story name="On" args={{ state: { kind: "on", phones: 2 }, words }} />
<Story name="Tested" args={{ state: { kind: "on", phones: 2 }, words, outcome: { kind: "tested", phones: 2 } }} />
<Story name="Failed" args={{ state: { kind: "off", phones: 0 }, words, outcome: { kind: "failed", title: "Notifications were not turned on", message: "The hub could not reach its store just now." } }} />
<Story name="Home Screen first" args={{ state: { kind: "cannot", why: "home-screen" }, words }} />
<Story name="Blocked" args={{ state: { kind: "blocked", phones: 1 }, words }} />
<Story name="Checking" args={{ state: { kind: "checking" }, words }} />
