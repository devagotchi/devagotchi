// The account's one stream, live (ADR 0017 point 4, sessions-and-events E3): one connection per
// page to the events the hub keeps for the signed-in account (`events_list`, asked as
// `text/event-stream`), from the moment it opens. Each event is the generated `Event`, in the
// catalog's words; a listener names the kinds it wants. The browser reconnects by itself and
// resumes after the last event it saw (`Last-Event-ID`), so nothing is missed while it was away.

import { eventsList, type Event } from "./generated/events.ts";

/** What opens the connection: the browser's EventSource, or a test's. */
export type Source = (url: string) => Pick<EventSource, "addEventListener" | "close">;

const browser: Source = (url) => new EventSource(url, { withCredentials: true });

/** One listener: the kinds it wants (none: every kind) and what it does with each. */
interface Listener {
  kinds: readonly string[];
  heard: (event: Event) => void;
}

/** The account's stream: open while something listens, closed when the last one stops. */
export class Live {
  private readonly source: Source;
  private readonly listeners = new Set<Listener>();
  private connection: ReturnType<Source> | undefined;

  constructor(source: Source = browser) {
    this.source = source;
  }

  /** Hear the events of `kinds` (none: all) as they are kept; the returned function stops. */
  listen(kinds: readonly string[], heard: (event: Event) => void): () => void {
    const listener = { kinds, heard };
    this.listeners.add(listener);
    this.open();
    return () => {
      this.listeners.delete(listener);
      if (this.listeners.size === 0) this.close();
    };
  }

  private open() {
    if (this.connection) return;
    const connection = this.source(eventsList.path);
    connection.addEventListener("message", (message) => this.hear((message as MessageEvent<string>).data));
    this.connection = connection;
  }

  private close() {
    this.connection?.close();
    this.connection = undefined;
  }

  /** One event as the hub sent it; anything unreadable is left, never guessed at. */
  private hear(data: string) {
    let event: Event;
    try {
      event = JSON.parse(data) as Event;
    } catch {
      return;
    }
    if (typeof event?.kind !== "string") return;
    for (const listener of this.listeners) {
      if (listener.kinds.length === 0 || listener.kinds.includes(event.kind)) listener.heard(event);
    }
  }
}

/** The kind the hub sends when what the person may do, what is on for them or what their plan
 * includes changed: the one answer is read again (ADR 0027 point 2). */
export const ACCESS_CHANGED = "access.changed";
