// Every word Cloud Admin › Settings › Updates shows (ui.md U8). The versions, times, reasons and
// change titles are the hub's (`updates_get`, from the updater's status on this server); these are
// the words around them. `refusals` is checked against the codes the three updates endpoints
// declare (`updates_get`, `updates_set`, `updates_act`).

const relative = new Intl.RelativeTimeFormat("en", { numeric: "auto" });
const number = new Intl.NumberFormat("en", { maximumFractionDigits: 1 });

/** How long ago `at` was by the hub's clock (`now`), both in Unix seconds, in the largest unit that fits. */
function ago(at: number, now: number): string {
  const secs = at - now;
  const size = Math.abs(secs);
  if (size < 45) return "just now";
  if (size < 3_600) return relative.format(Math.round(secs / 60), "minute");
  if (size < 86_400) return relative.format(Math.round(secs / 3_600), "hour");
  if (size < 60 * 86_400) return relative.format(Math.round(secs / 86_400), "day");
  return relative.format(Math.round(secs / (30 * 86_400)), "month");
}

/** A size in bytes, in the unit a person reads. */
function size(bytes: number): string {
  const units = ["KiB", "MiB", "GiB", "TiB"];
  if (bytes < 1024) return `${bytes} ${bytes === 1 ? "byte" : "bytes"}`;
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${number.format(value)} ${units[unit]}`;
}

/** A version as a person reads it: the commit it was built from, short, else its image's digest, short. */
function version(revision: string | null | undefined, digest: string | null | undefined): string {
  if (revision) return revision.slice(0, 7);
  if (digest) return `image ${digest.replace(/^sha256:/, "").slice(0, 12)}`;
  return "a version with no name";
}

export const updates = {
  title: "Updates",
  summary: "The version that runs, and taking new ones.",
  help: "Which versions this service takes, what it runs now, each update and rollback with its reason, and the backups taken before them. The updater on the server does what you ask here within a minute.",
  loading: "Reading the updates…",
  /** This page: a refusal whose `next` is here offers no link to it. */
  paths: { here: "/cloud/settings/updates" },
  ago,
  size,
  version,

  elsewhere: {
    title: "Updates are managed elsewhere",
    body: "This service is updated by the platform or the installer it was set up with, not from here, so there is nothing to change on this screen.",
  },

  status: {
    current: { title: "Up to date", body: "Nothing newer is on this channel." },
    newer: (to: string) => ({ title: `A newer version is ready: ${to}`, body: "What it changes is listed below." }),
    held: { title: "Updates are held", body: "The updater keeps what runs now and takes nothing new until updates are let through again." },
    heldNewer: (to: string) => `A newer version waits: ${to}.`,
    stale: (when: string) => ({
      title: `The updater has not run since ${when}`,
      body: "What is shown is from its last run. Nothing here changes, and nothing asked is done, until it runs again on the server.",
    }),
    never: {
      title: "The updater has not run yet",
      body: "Once it runs on the server, what runs here, its channel and its history appear on this screen.",
    },
    rolledBack: { title: "The last update rolled back", body: "The version before it runs again." },
    failed: { title: "The last update failed", body: "What ran before still runs." },
    at: (when: string) => `On ${when}.`,
  },

  now: {
    title: "What runs now",
    version: "Version",
    since: "Running since",
    unknown: "Not known yet",
    channel: "Channel",
    checked: "Last checked",
    detail: "Technical detail",
    image: "Image",
    follows: "Follows",
    newest: "Newest on the channel",
  },

  /** The channels, as `updates_set` takes them, with what each means. */
  channels: {
    release: { label: "Release", help: "Stable releases only." },
    main: { label: "Main", help: "Every push, as soon as it is built." },
    tag: { label: "Pinned", help: "One version, kept until another is chosen." },
  } as Record<string, { label: string; help: string }>,
  pinnedTo: (tag: string) => `Pinned to ${tag}`,

  controls: {
    title: "Channel and holding",
    description: "Which versions this service takes, and whether it takes them now.",
    channel: "Channel",
    version: "Version",
    versionHint: "As its release names it, such as v0.2.0.",
    save: "Save channel",
    saving: "Saving…",
    saved: (channel: string) => `Saved: ${channel}`,
    hold: "Hold updates",
    holdHint: "On: the updater keeps what runs now and takes nothing new, even when a newer version is ready.",
    held: "Updates held",
    released: "Updates let through",
    pickedUp: "The updater picks it up within a minute.",
  },

  acts: {
    update_now: { label: "Update now", busy: "Asking…", asked: "Update now: asked. The updater picks it up within a minute." },
    roll_back: { label: "Roll back", busy: "Asking…", asked: "Roll back: asked. The updater picks it up within a minute." },
    backup_now: { label: "Back up now", busy: "Asking…", asked: "Back up now: asked. The updater picks it up within a minute." },
  },

  rollBack: {
    title: (to: string) => `Roll back to ${to}?`,
    titleUnknown: "Roll back to the version before?",
    description: "The version that ran here before this one runs again.",
    body: (from: string, to: string) =>
      `${to}, the version that ran here before, runs again. ${from}, which runs now, stops and will not be tried again; a newer version on the channel still can be.`,
    bodyUnknown: (from: string) =>
      `${from}, which runs now, stops and will not be tried again; a newer version on the channel still can be.`,
    confirm: "Roll back",
    cancel: "Cancel",
    close: "Close",
  },

  notes: {
    title: "What the newer version changes",
    description: (count: number, from: string, to: string) =>
      `${count === 1 ? "1 change" : `${count} changes`} from ${from} to ${to}.`,
    label: "Changes in the newer version",
    none: "The changes could not be listed. The newer version is still ready.",
  },

  history: {
    title: "History",
    description: "Each update, rollback and failure, newest first.",
    label: "Update history",
    empty: "Nothing has happened yet. Each update, rollback and failure is listed here, newest first.",
    outcomes: {
      deployed: "Deployed",
      unchanged: "No change",
      rolled_back: "Rolled back",
      failed: "Failed",
      paused: "Held",
    } as Record<string, string>,
  },

  backups: {
    title: "Backups",
    description: "The database and the service's files, newest first.",
    label: "Backups",
    empty: "No backup has been taken yet. Each one is listed here, newest first.",
    ok: "Done",
    failed: "Failed",
    sizes: (db: string | null, state: string | null) =>
      [db === null ? null : `database ${db}`, state === null ? null : `files ${state}`].filter(Boolean).join(", "),
  },

  stale: {
    title: "Could not read the updates again",
    body: (when: string) => `What is shown is as of ${when}.`,
  },

  /** What each refusal the updates endpoints declare says. */
  refusals: {
    not_found: { title: "Updates are not on this service" },
    not_from_this_hub: { title: "Change it from this service's own page" },
    sign_in_required: { title: "Sign in again to see the updates" },
    not_permitted: { title: "Your role cannot do this" },
    issuer_unavailable: { title: "The service could not answer just now" },
    invalid_request: { title: "That was not understood" },
    invalid_channel: { title: "That channel is not offered" },
    invalid_tag: { title: "That is not a version to pin" },
    updates_unavailable: { title: "Updates are managed elsewhere" },
    unknown_act: { title: "That is not something the updater does" },
    nothing_to_roll_back: { title: "There is no earlier version to roll back to" },
  } as Record<string, { title: string }>,
};
