// The one answer (ADR 0027 point 2): who the browser is, what they may do, what is on for them and
// what their plan includes, as the engine answers `identity_session_get`. The root layout reads it
// once, keeps it here and gives it to both shells and every page by context; it reads it again
// when the account's stream says `access.changed` (a role given or taken, a flag's rule, a plan).
// Nothing else asks the engine who the browser is. A page or a navigation entry declares what it
// needs in its meta.ts (`Requires`); it is shown only when the answer allows it. The engine checks
// every permission, flag and entitlement again on every call, whatever is shown.

import { getContext, setContext } from "svelte";
import { call } from "../api/call.ts";
import type { EntitlementKey, FlagKey } from "../api/generated/access.ts";
import { identitySessionGet, type Permission, type SessionAnswer } from "../api/generated/identity.ts";
import { ACCESS_CHANGED, Live } from "../api/live.ts";

/** What a page, a tab or a navigation entry needs to be shown, as its meta.ts declares it. */
export interface Requires {
  /** A permission the person must hold (Cloud Admin's pages). */
  access?: Permission;
  /** A flag that must be on for them: a release flag off removes the page. */
  flag?: FlagKey;
  /** What their plan must include: not included, the page stays and shows the offer. */
  entitlement?: EntitlementKey;
}

/** What the person holds, as the rules below read it. */
export type Answer = Pick<SessionAnswer, "permissions" | "flags">;

/** Whether `answer` holds `permission`. */
export const holds = (answer: Pick<SessionAnswer, "permissions"> | undefined, permission: Permission) =>
  answer?.permissions.includes(permission) ?? false;

/** Whether flag `key` is on in `answer`: a switch that is true. A word flag is read by `word`. */
export const on = (answer: Pick<SessionAnswer, "flags"> | undefined, key: FlagKey) => answer?.flags[key] === true;

/** The word flag `key` holds in `answer`, if it holds one. */
export const word = (answer: Pick<SessionAnswer, "flags"> | undefined, key: FlagKey) => {
  const value = answer?.flags[key];
  return typeof value === "string" ? value : undefined;
};

/** Whether what `requires` asks is in `answer`: the permission held and the flag on. An
 * entitlement never hides anything: its page shows the offer. */
export const allows = (answer: Answer | undefined, requires: Requires) =>
  (requires.access === undefined || holds(answer, requires.access)) && (requires.flag === undefined || on(answer, requires.flag));

/** The one answer, kept: read once, and again when the stream says access changed. */
export class Access {
  answer = $state<SessionAnswer | undefined>();
  failed = $state(false);
  private stop: (() => void) | undefined;
  private readonly read: () => Promise<SessionAnswer>;
  private readonly live: Live;

  constructor(read: () => Promise<SessionAnswer> = () => call(identitySessionGet, undefined), live = new Live()) {
    this.read = read;
    this.live = live;
  }

  /** Read the answer (again); a failure keeps the answer already held. */
  async load(): Promise<void> {
    try {
      this.answer = await this.read();
      this.failed = false;
    } catch {
      this.failed = this.answer === undefined;
    }
    // Signed in, the account's stream says when to read it again; signed out there is none.
    if (this.answer?.signed_in && !this.stop) this.stop = this.live.listen([ACCESS_CHANGED], () => void this.load());
    if (!this.answer?.signed_in && this.stop) this.end();
  }

  /** Stop listening (the layout goes). */
  end(): void {
    this.stop?.();
    this.stop = undefined;
  }
}

const KEY = Symbol("access");

/** The root layout gives the one answer to everything under it. */
export function giveAccess(access: Access): void {
  setContext(KEY, access);
}

/** A shell or a page reads the one answer; outside the root layout (a story) there is none. */
export function access(): Access | undefined {
  return getContext<Access | undefined>(KEY);
}
