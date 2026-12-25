// What `updates_get` answers, shaped exactly as the generated types (`UpdatesAnswer`), for the
// stories and tests of Settings › Updates: a hub on the development channel up to date, with a
// newer version ready, held, pinned, after a rollback, with acts asked and not yet done, with an
// updater that stopped or never ran, as staff see it, and a hub whose updates are managed elsewhere.
// The hub's side (U2) is built alongside; these follow the handshake in
// `.ai/deployment/plans/operator-controlled-updates.md`.

import type { BackupRecord, ChangeNote, Deployed, UpdateEvent, UpdatesAnswer } from "../../../../../api/generated/updates.ts";

/** The hub's clock in every fixture: 2026-12-21 15:00 UTC. */
export const NOW = 1_797_865_200;

const image = (hex: string) => `sha256:${hex}`;

/** The images in these answers: what runs, the ones before it, a newer one, and one that failed. */
export const images = {
  running: { digest: image("e2842ac3976301d43039233149334aac1bca1e58321c0d83a6a875c2aaa43269"), revision: "6028503644f499f65adacf29978b2ca3458a56c2" },
  before: { digest: image("5207e7fc6c923826da9159c5a5c80c30d6c4316f823e7fc6e881e87535a6dba1"), revision: "f2b68d381c8db39b4bb0762b945813d76298404d" },
  older: { digest: image("d57940242cbf445a755f773dc82f72b0edc8bfad7c0135007b6340ebae4c29ee"), revision: "208ce1f0b8bd8e26403a0c5db3ce916416bd9669" },
  newest: { digest: image("97ae052a0dcab27335f9aaf162450bb3288a40df56a0d1c50f182153c81e3367"), revision: "513a7b425a241f5d84158bc7227d0919e5b7e3ae" },
  bad: { digest: image("61bc9aa120a4552b55efe5df9a5e59dc1c9313a8f101352d5c4fbb56a4d7b956"), revision: "7d1f05eaea970d74c15dbaa7acff406db1d5486b" },
};

const running: Deployed = { ...images.running, since: 1_797_804_300 };
const newest: Deployed = { ...images.newest, since: null };

const deployed = (at: number, what: { digest: string; revision: string }): UpdateEvent => ({ at, outcome: "deployed", ...what, reason: null });

const history: UpdateEvent[] = [
  { at: 1_797_862_320, outcome: "unchanged", ...images.running, reason: null },
  deployed(1_797_804_300, images.running),
  deployed(1_797_735_600, images.before),
  deployed(1_797_649_200, images.older),
];

const backups: BackupRecord[] = [
  { at: 1_797_822_000, ok: true, db_bytes: 48_213_117, state_bytes: 7_340_032, reason: null },
  { at: 1_797_735_600, ok: true, db_bytes: 47_906_304, state_bytes: 7_301_120, reason: null },
];

const notes: ChangeNote[] = [
  { revision: "513a7b425a241f5d84158bc7227d0919e5b7e3ae", title: "Machines: a machine's disk use shown on its card" },
  { revision: "a3f9e0c2d6b14e8f97a2c5d0b3e6f1a4c7d9e2b5", title: "Sign-in: a passkey can be renamed" },
  { revision: "c81d4b7e2f05a9c3d6e8b1f4a7c0d3e6b9f2a5c8", title: "Fix: a board's filter kept after a reload" },
];

/** On the development channel, up to date, with two good backups. */
/** What a rollback would deploy: the version that ran before the one running. */
const rollBackTo: Deployed = { ...images.before, since: 1_797_735_600 };

export const upToDate: UpdatesAnswer = {
  available: true,
  channel: "main",
  tag: null,
  paused: false,
  track: "ghcr.io/example/hub:main",
  checked_at: 1_797_865_020,
  updater_stale: false,
  running,
  newest: null,
  roll_back_to: rollBackTo,
  pending: [],
  history,
  backups,
  notes: [],
  can_change: true,
  server_now: NOW,
};

/** A newer version is on the channel, with what it changes. */
export const newerReady: UpdatesAnswer = { ...upToDate, newest, notes };

/** Updates held while a newer version waits. */
export const held: UpdatesAnswer = {
  ...newerReady,
  paused: true,
  history: [{ at: 1_797_862_320, outcome: "paused", ...images.newest, reason: "Updates are held, so the newer version waits." }, ...history.slice(1)],
};

/** Pinned to one version. */
export const pinned: UpdatesAnswer = { ...upToDate, channel: "tag", tag: "v0.2.0", track: "ghcr.io/example/hub:0.2.0" };

/** The last update came up unhealthy and was rolled back; an older update failed; last night's backup failed. */
export const rolledBack: UpdatesAnswer = {
  ...upToDate,
  history: [
    {
      at: 1_797_856_800,
      outcome: "rolled_back",
      ...images.running,
      reason: "7d1f05e answered unhealthy for 2 minutes after it started, so 6028503 runs again; 7d1f05e will not be tried again.",
    },
    deployed(1_797_856_620, images.bad),
    { at: 1_797_820_000, outcome: "failed", digest: null, revision: null, reason: "The image could not be pulled: the registry answered 503." },
    ...history.slice(1),
  ],
  backups: [{ at: 1_797_822_000, ok: false, db_bytes: null, state_bytes: null, reason: "The database dump stopped: no space left on the disk." }, ...backups.slice(1)],
};

/** Update now and Back up now asked, the updater yet to answer. */
export const asked: UpdatesAnswer = { ...newerReady, pending: ["update_now", "backup_now"] };

/** The updater last ran five and a half hours ago. */
export const stale: UpdatesAnswer = { ...upToDate, checked_at: 1_797_845_400, updater_stale: true };

/** Installed, its updater yet to run once. */
export const neverRun: UpdatesAnswer = {
  ...upToDate,
  channel: "release",
  track: "ghcr.io/example/hub:latest",
  checked_at: null,
  updater_stale: true,
  running: null,
  roll_back_to: null,
  history: [],
  backups: [],
};

/** As staff see it: read, not changed. */
export const staffSees: UpdatesAnswer = { ...newerReady, can_change: false };

/** A hub with no control folder shared with an updater. */
export const elsewhere: UpdatesAnswer = {
  available: false,
  channel: "release",
  tag: null,
  paused: false,
  track: null,
  checked_at: null,
  updater_stale: false,
  running: null,
  newest: null,
  roll_back_to: null,
  pending: [],
  history: [],
  backups: [],
  notes: [],
  can_change: true,
  server_now: NOW,
};
