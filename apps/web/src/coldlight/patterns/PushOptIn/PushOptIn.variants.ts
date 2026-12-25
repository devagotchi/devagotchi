import type { ComponentMeta } from "../../catalog/types.ts";

/** Where this device's notifications are, as the screen reads them from the browser and the hub. */
export type PushOptInState =
  /** Being read. */
  | { kind: "checking" }
  /** This device cannot get them here: the hub sends none, the browser cannot, or (an iPhone or
   *  iPad) only once the app is on the Home Screen. */
  | { kind: "cannot"; why: "hub" | "browser" | "home-screen" }
  /** The person blocked them for this site; only the browser's settings undo that. */
  | { kind: "blocked"; phones: number }
  /** Off or on here; `phones` is how many of the person's devices the hub notifies. */
  | { kind: "off" | "on"; phones: number };

/** What happened last, said under the switch. */
export type PushOptInOutcome =
  | { kind: "tested"; phones: number }
  | { kind: "failed"; title: string; message: string };

/** Its words, from the screen's content.ts. */
export interface PushOptInWords {
  /** The switch's words: what it turns on. */
  label: string;
  checking: string;
  /** Under the switch: what being on means, with how many devices get them. */
  hintOn: (phones: number) => string;
  hintOff: (phones: number) => string;
  cannot: Record<"hub" | "browser" | "home-screen", { title: string; body: string }>;
  blocked: { title: string; body: string };
  test: string;
  /** The test went out: to how many devices, and what to look for. */
  tested: (phones: number) => { title: string; body: string };
}

export const meta = {
  name: "PushOptIn",
  level: "pattern",
  summary:
    "Turning this device's notifications on or off, and proving them with a test: so approvals and what needs the person reach their phone while their AI keeps working.",
  use: "Wherever a person decides whether this device is told: their notifications page, and once on a page that waits on them. The screen reads the browser and the hub (src/api/push.ts, notify_push_get) and passes the state; this draws it.",
  avoid: "A setting that is only on or off with nothing to prove: use a Switch.",
  variants: {},
  props: [
    { name: "state", type: "PushOptInState", required: true, description: "Where this device is: checking, cannot (and why), blocked, off or on with how many devices the hub notifies." },
    { name: "words", type: "PushOptInWords", required: true, description: "Its words, from the screen's content.ts." },
    { name: "busy", type: "boolean", description: "Turning on or off is under way: the switch waits and says so." },
    { name: "testing", type: "boolean", description: "The test is being sent." },
    { name: "outcome", type: "PushOptInOutcome", description: "What happened last: the test reached so many devices, or why something failed, in the hub's words." },
    { name: "onchange", type: "(on: boolean) => void", description: "The person flipped the switch: turn this device on (ask the browser, then the hub) or off." },
    { name: "ontest", type: "() => void", description: "Send a test approval to every device the hub notifies." },
  ],
  a11y: "The switch is a native switch named by its label, its hint read with it. What cannot be done here, and why, is a notice in its place, never a switch that cannot work. The outcome of a flip or a test is announced as it appears (a live notice). Every control is at least 48 dp.",
  example:
    '<PushOptIn state={{ kind: "off", phones: 1 }} words={content.push} onchange={(on) => (on ? turnOn() : turnOff())} ontest={test} />',
} as const satisfies ComponentMeta;
