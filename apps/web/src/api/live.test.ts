import { describe, expect, it } from "vitest";
import { eventsList } from "./generated/events.ts";
import { ACCESS_CHANGED, Live, type Source } from "./live.ts";

/** A connection a test drives: what was opened, and a way to send it a message. */
function fake() {
  const opened: string[] = [];
  const listeners: Array<(message: MessageEvent<string>) => void> = [];
  let closed = 0;
  const source: Source = (url) => {
    opened.push(url);
    return {
      addEventListener: ((_: string, heard: (message: MessageEvent<string>) => void) => listeners.push(heard)) as EventSource["addEventListener"],
      close: () => {
        closed += 1;
      },
    };
  };
  const send = (data: unknown) => listeners.forEach((heard) => heard(new MessageEvent("message", { data: typeof data === "string" ? data : JSON.stringify(data) })));
  return { source, opened, send, closed: () => closed };
}

const event = (kind: string, seq = 1) => ({ seq, kind, actor: { kind: "system", id: "hub", name: "hub" }, subject: null, session: null, client: null, facts: {}, words: "", link: null, at: 1 });

describe("the account's live stream", () => {
  it("opens one connection to the account's events while something listens, and closes it after the last", () => {
    const { source, opened, closed } = fake();
    const live = new Live(source);
    const stopOne = live.listen([ACCESS_CHANGED], () => {});
    const stopTwo = live.listen([], () => {});
    expect(opened).toEqual([eventsList.path]);
    stopOne();
    expect(closed()).toBe(0);
    stopTwo();
    expect(closed()).toBe(1);
  });

  it("hands each listener the kinds it asked for, and leaves what it cannot read", () => {
    const { source, send } = fake();
    const live = new Live(source);
    const access: string[] = [];
    const every: string[] = [];
    live.listen([ACCESS_CHANGED], (heard) => access.push(heard.kind));
    live.listen([], (heard) => every.push(heard.kind));
    send(event("machine.online"));
    send(event(ACCESS_CHANGED, 2));
    send("not json");
    send({ nothing: true });
    expect(access).toEqual([ACCESS_CHANGED]);
    expect(every).toEqual(["machine.online", ACCESS_CHANGED]);
  });
});
