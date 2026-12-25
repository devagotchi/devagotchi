// Every word Cloud Admin › Settings › Database shows (ui.md U8). The database's facts, its
// extensions, its migrations and what its vault keeps are the hub's (`database_get`,
// `database_vault_get`); these are the words around them, plain first, the technical names one step
// away (U14). `refusals` is checked against the codes those endpoints declare.

const number = new Intl.NumberFormat("en");
const n = (value: number) => number.format(value);
const plural = (count: number, one: string, many: string) => `${n(count)} ${count === 1 ? one : many}`;

/** Bytes as a person reads a size: KB, MB, GB, one decimal past ten. */
function size(bytes: number) {
  const units = ["bytes", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return unit === 0 ? `${n(value)} bytes` : `${value >= 10 ? Math.round(value) : value.toFixed(1)} ${units[unit]}`;
}

export const database = {
  title: "Database",
  summary: "Where the service keeps everything: whether it is healthy, how full it is, and what it keeps locked.",
  help: [
    "Everything the service knows is kept in one PostgreSQL database: the accounts, the spaces, the boards, the connections and the settings. This page reads it as it is right now.",
    "Keys, passwords and tokens are locked before they are kept: each one sealed with a key only this server holds, and bound to its own place, so a copy of the database opens none of them. They are never shown, here or anywhere. You see what each one is, which part of the service keeps it, when it was saved and, where it helps tell keys apart, its last few characters.",
    "pgvector is an addition to PostgreSQL that lets the database find things by what they mean, not only by the words they use. The service adds it to its database by itself when the server has it.",
  ],
  loading: "Reading the database…",
  refusedTitle: "The database could not be read",
  retry: "Try again",
  paths: { here: "/cloud/settings/database", updates: "/cloud/settings/updates" },

  status: {
    healthy: "Healthy",
    readOnly: "Read only",
    noVector: "No pgvector",
  },

  figures: {
    size: "Size",
    sizeText: size,
    connections: "Connections in use",
    connectionsText: (inUse: number, limit: number) => `${n(inUse)} of ${n(limit)}`,
    answered: "Answered in",
    ms: (value: number) => `${n(value)} ms`,
    version: "PostgreSQL",
  },

  connections: {
    title: "Connections",
    meter: "Connections open to the server",
    meterText: (inUse: number, limit: number) => `${n(inUse)} of ${n(limit)} in use`,
    here: (count: number) => `${plural(count, "is", "are")} this service's own.`,
    reserved: (count: number) => `${plural(count, "more is", "more are")} kept back for the database's administrators.`,
    full: "The server is close to the most connections it takes. The service waits for one to free up before it answers; if this stays, the server needs a higher limit.",
  },

  server: {
    title: "The server",
    version: "Version",
    place: "Where it is",
    started: "Running since",
    readOnly: "Read only",
    readOnlyYes: "Yes: a standby that only reads. Changes wait until it is the main server again.",
    readOnlyNo: "No",
    walls: "Each space sees only its own rows",
    wallsYes: "Yes: the database itself keeps each customer's rows apart.",
    wallsNo: "No: the service signs in as a role that can see every space's rows. Run it as one that cannot (the hub's own role).",
  },

  vector: {
    title: "Search by meaning",
    name: "pgvector",
    present: (version: string) => `pgvector ${version} is in the database.`,
    presentBody: "The database can keep what things mean and find the closest ones. Nothing is turned off.",
    turnsOff: "Turned off without it",
    /** What needs pgvector, by the key the hub names it by. */
    features: {
      search_by_meaning: "Searching tickets, notes and lessons by what they mean, as it comes",
    } as Record<string, string>,
    /** Why it is missing, by the hub's code: what happened, then what to do. */
    missing: {
      not_offered: {
        title: "This database's server does not have pgvector",
        body: "Its PostgreSQL was installed without it. The service's own install moves to the PostgreSQL image that has it on its next update, with the data as it is; a server you run yourself needs the pgvector package for its version.",
      },
      not_permitted: {
        title: "The service may not add pgvector",
        body: "The server has it, and the account the service signs in with may not add it. Someone with the database's administrator account adds it once (CREATE EXTENSION vector); the service sees it at its next start.",
      },
      not_loadable: {
        title: "pgvector is in the database, and this server cannot load it",
        body: "The database was moved to a server without it. Move it back to one with pgvector, as the service's own install runs.",
      },
      refused: {
        title: "The server would not add pgvector",
        body: "It gave the reason below. Once that is put right, the service adds it at its next start.",
      },
      next_start: {
        title: "pgvector arrives at the next start",
        body: "The server has it now, and did not when the service last started. The service adds it to its database when it next starts, with its next update.",
      },
    } as Record<string, { title: string; body: string }>,
    said: "What the server said",
  },

  extensions: {
    title: "Extensions",
    label: "The database's extensions",
    detail: (count: number) => plural(count, "extension", "extensions"),
    columns: { name: "Name", version: "Version", schema: "Schema" },
  },

  histories: {
    title: "The tables' layout",
    upToDate: "Up to date",
    ahead: "Changed by a newer version",
    behind: "Behind this version",
    /** Whose tables each set of changes is for. */
    kinds: {
      hub: "The service's own tables",
      boards: "The boards' tables",
      store: "The store's receipts",
      edition: "This edition's own tables",
    } as Record<string, string>,
    applied: (applied: number, newest: number | null) =>
      newest === null ? "No change yet" : `${plural(applied, "change", "changes")}, the newest number ${n(newest)}`,
    newest: (description: string) => `Newest: ${description}.`,
    aheadBody: (newest: number, known: number) =>
      `A newer version of the service changed these tables (to ${n(newest)}); this one knows changes up to ${n(known)}. They still open, and the newer version's changes wait for it.`,
    technical: "Where each is recorded",
  },

  vault: {
    title: "What is kept locked",
    summary: "Every key, password and token the service keeps, by what it is and where. None is ever shown.",
    label: "Every secret the service keeps sealed",
    count: (count: number) => plural(count, "secret kept locked", "secrets kept locked"),
    empty: {
      title: "Nothing is kept locked yet",
      body: "When you connect a provider, a sign-in method or an outside service, its key is locked and listed here.",
    },
    columns: { what: "What", of: "For", keptBy: "Kept by", saved: "Saved", endsWith: "Ends with" },
    /** What each secret is, by the hub's key. */
    what: {
      sign_in_secret: "Sign-in client secret",
      clickhouse_password: "Statistics database password",
      signal_token: "Signal sink token",
      signal_secret: "Signal sink signing secret",
      vaultix_secret: "Vaultix machine identity's secret",
      connection_key: "Outside service's key",
      provider_credential: "Provider's credential",
    } as Record<string, string>,
    /** The part of the service that keeps it, by domain. */
    domains: {
      identity: "Sign-in",
      ops: "Statistics",
      notify: "Signals",
      connections: "Connections",
      providers: "Providers",
    } as Record<string, string>,
    notRecorded: "Not recorded",
    noHint: "Not kept",
    details: "Where it is kept",
    name: "Sealed under",
    table: "Table",
    customers: "Each customer's own keys are kept the same way in their own space, and only they see them.",
    sessions: "Sign-in sessions keep their identity provider's tokens locked under a key of their own, and are not listed here.",
  },

  refusals: {
    not_found: "Only the people who run this hub see its database",
    not_from_this_hub: "Only from this hub's own pages",
    not_permitted: "Your role does not include the service's settings",
    issuer_unavailable: "The hub could not read its database just now",
  } as Record<string, string>,
};
