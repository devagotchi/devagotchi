// The answers the add-a-machine screen's stories and tests show, typed against the generated
// machines types: a change to the Rust shape stops these from compiling. They are shaped as
// `engine/hub/src/machines/manage.rs` `machine_added` and `machines/readiness/`
// `machine_ready` write them, on a hub with its own accounts (its lines carry no code).

import { ApiError } from "../../../../api/call.ts";
import type { KnowledgeEntry } from "../../../../api/generated/knowledge.ts";
import type { MachineAdded, MachineReady } from "../../../../api/generated/machines.ts";
import { Knowledge } from "../../../../api/knowledge.ts";

export const added: MachineAdded = {
  name: "desk",
  code: "dgj_V5Q2mN8xK1",
  expires_at: 1_796_220_000,
  linux: "curl -fsSL https://hub.test/add/desk | sh",
  windows: "irm https://hub.test/add/desk.ps1 | iex",
  docker:
    "curl -fsSL https://hub.test/join/dgj_V5Q2mN8xK1.compose.yml -o compose.yml && docker compose -f compose.yml up -d",
  host: "curl -fsSL https://hub.test/join/dgj_V5Q2mN8xK1.host.sh | sudo sh",
  manual:
    "Download the archive and SHA256SUMS from https://hub.test/dist/ for this machine, check the sum, unpack, then: printf '%s\\n' 'dgj_V5Q2mN8xK1' | devagotchi link enroll --state-dir ~/.local/state/devagotchi-link --hub https://hub.test --device t4f0c2a-desk --broker <broker-endpoint>",
  approve: "https://hub.test/device",
  server: "curl -fsSL https://hub.test/join/dgj_V5Q2mN8xK1 | sudo sh",
};

/** A hub without its own accounts: the line carries the code, and there is nothing to approve. */
export const withCode: MachineAdded = {
  ...added,
  linux: "curl -fsSL https://hub.test/join/dgj_V5Q2mN8xK1 | sh",
  windows: "irm https://hub.test/join/dgj_V5Q2mN8xK1.ps1 | iex",
  approve: null,
};

export const notEnrolled: MachineReady = {
  name: "desk",
  state: "not_enrolled",
  message: "desk has not joined yet.",
  next: "Run its line on the machine. Where it shows a code, approve that code here, signed in to this hub.",
};

export const offline: MachineReady = {
  name: "desk",
  state: "offline",
  message: "desk joined, and its link is not connected yet.",
  next: "It connects within a minute of joining. If it does not, check the machine is on and online.",
};

export const silent: MachineReady = {
  name: "desk",
  state: "link_up_broker_silent",
  message: "desk: Its link is connected, but its broker did not answer within 2 seconds, so nothing can run there yet.",
  next: "Wait a moment and look again: a broker that just started takes a few seconds. If it stays silent, machine_inspect says why, and machine_update restarts it.",
};

export const online: MachineReady = {
  name: "desk",
  state: "online",
  message: "desk is online: its broker answered.",
  next: null,
};

export const revoked: MachineReady = {
  name: "desk",
  state: "revoked",
  message: "desk was revoked, so it will not come back under this name.",
  next: "Add it again under another name.",
};

/** The browser is not signed in: `next` is the hub's sign-in page. */
export const signedOut = new ApiError(
  "sign_in_required",
  "Sign in to add a machine to your account.",
  "/auth/login?return_to=%2Fmachines%2Fadd",
  401,
);

/** The name is in use: `next` is this screen, to choose another. */
export const nameTaken = new ApiError(
  "name_taken",
  '"desk" is already in use on this hub; choose another name',
  "/machines/add",
  400,
);

/** The account holds all the machines it may. */
export const limit = new ApiError(
  "machine_limit",
  "This account holds 1 machine, the most an account nobody secured may hold. Secure it to add more.",
  "/account",
  403,
);

/** The entries of the built-in site (`engine/hub/site/default/content/knowledge.json`) this screen names, as `knowledge_list` answers them. */
export const knowledgeEntries: KnowledgeEntry[] = [
  {
    "id": "agenticff.wip.kanban",
    "domain": "agenticff",
    "topic": "wip",
    "kind": "did_you_know",
    "title": null,
    "text": "Limits on work in progress come from Kanban, which began in Toyota's factories: cards controlled how much was made at a time.",
    "refs": [],
    "source": "https://en.wikipedia.org/wiki/Kanban",
    "level": "start"
  },
  {
    "id": "machines.broker.term",
    "domain": "machines",
    "topic": "broker",
    "kind": "term",
    "title": "Broker",
    "text": "The small program on each machine that runs what your AI asks and keeps a job going even when the AI disconnects.",
    "refs": [],
    "source": null,
    "level": "start"
  },
  {
    "id": "machines.join.one-line",
    "domain": "machines",
    "topic": "join",
    "kind": "drop",
    "title": "Why one line is enough",
    "text": "The line holds a code that works once. It installs the program, joins this machine to your account and starts it with the computer. The machine connects out to the hub, so you open no port and share no password.",
    "refs": [
      {
        "label": "Adding machines",
        "href": "/docs"
      }
    ],
    "source": null,
    "level": "start"
  },
  {
    "id": "machines.machine.term",
    "domain": "machines",
    "topic": "machine",
    "kind": "term",
    "title": "Machine",
    "text": "A computer your AI can work on through this hub: a server, a PC, a laptop or a container.",
    "refs": [],
    "source": null,
    "level": "start"
  },
  {
    "id": "machines.ssh.origin",
    "domain": "machines",
    "topic": "ssh",
    "kind": "did_you_know",
    "title": null,
    "text": "SSH was written in 1995 by Tatu Ylönen, after a password-sniffing attack on his university's network.",
    "refs": [],
    "source": "https://en.wikipedia.org/wiki/Secure_Shell",
    "level": "deep"
  }
];

export const knowledge = new Knowledge(knowledgeEntries);
