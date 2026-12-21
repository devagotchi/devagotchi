import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../../../api/call.ts";
import { updatesAct, updatesGet, updatesSet, type UpdatesAnswer } from "../../../../../api/generated/updates.ts";
import { content } from "../../content.ts";
import { updates as t } from "./content.ts";
import words from "./content.ts?raw";
import { asked, elsewhere, held, neverRun, newerReady, NOW, pinned, rolledBack, stale, staffSees, upToDate } from "./fixtures.ts";
import { previousVersion, REREAD_EVERY_MS, statusOf, whileVisible, type UpdatesState } from "./state.ts";
import UpdatesView from "./UpdatesView.svelte";

// jsdom has no showModal(): open and close only set the attribute, as the browser does.
const native = { show: HTMLDialogElement.prototype.showModal, close: HTMLDialogElement.prototype.close };
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement) {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function (this: HTMLDialogElement) {
    this.removeAttribute("open");
  };
});
afterAll(() => {
  HTMLDialogElement.prototype.showModal = native.show;
  HTMLDialogElement.prototype.close = native.close;
});

const shown = (answer: UpdatesAnswer, more: Partial<Extract<UpdatesState, { kind: "shown" }>> = {}): { view: UpdatesState } => ({
  view: { kind: "shown", answer, ...more },
});
const statusLine = () => document.querySelector<HTMLElement>("[data-status]")!;
const button = (name: string) => screen.getByRole("button", { name });
const refused = (code: string, message: string) => new ApiError(code, message, t.paths.here, 400);

describe("UpdatesView", () => {
  it("shows what runs now, since when, the channel it follows, and that it is up to date", () => {
    render(UpdatesView, shown(upToDate));
    expect(statusLine().textContent).toContain(t.status.current.title);
    expect(document.querySelector(".facts dd code")?.textContent).toBe("6028503");
    const since = document.querySelector<HTMLTimeElement>(`time[datetime='${new Date(upToDate.running!.since! * 1000).toISOString()}']`);
    expect(since?.title).toBe(content.time(upToDate.running!.since!));
    expect(since?.textContent).toBe("17 hours ago");
    expect(document.querySelector("[data-channel='main']")?.textContent?.trim()).toBe(t.channels.main?.label);
    expect(document.querySelector(".facts")?.textContent).toContain(t.channels.main!.help);
  });

  it("offers a refusal's next page as a link, unless it is this page", () => {
    const error = new ApiError("sign_in_required", "Your session ended.", "/login?next=/cloud/settings/updates", 401);
    render(UpdatesView, shown(upToDate, { error: { change: "update_now", error } }));
    const link = within(screen.getByRole("alert")).getByRole("link", { name: content.goNext });
    expect(link.getAttribute("href")).toBe(error.next);
  });

  it("says a newer version is ready, and lists what it changes", () => {
    render(UpdatesView, shown(newerReady));
    expect(statusLine().textContent).toContain(t.status.newer("513a7b4").title);
    const changes = screen.getByRole("list", { name: t.notes.label });
    expect(within(changes).getAllByRole("listitem")).toHaveLength(3);
    expect(screen.getByText(t.notes.description(3, "6028503", "513a7b4"))).toBeTruthy();
    expect(screen.getByText("Sign-in: a passkey can be renamed")).toBeTruthy();
  });

  it("says updates are held and that a newer version waits, with the switch on", () => {
    render(UpdatesView, shown(held));
    expect(statusLine().textContent).toContain(t.status.held.title);
    expect(statusLine().textContent).toContain(t.status.heldNewer("513a7b4"));
    expect(screen.getByRole("switch", { name: t.controls.hold }).getAttribute("aria-checked")).toBe("true");
  });

  it("says when the updater last ran, once it has stopped", () => {
    render(UpdatesView, shown(stale));
    expect(statusLine().textContent).toContain(t.status.stale(content.time(stale.checked_at!)).title);
  });

  it("says the updater has not run yet, with nothing in the history or the backups", () => {
    render(UpdatesView, shown(neverRun));
    expect(statusLine().textContent).toContain(t.status.never.title);
    expect(screen.getByText(t.history.empty)).toBeTruthy();
    expect(screen.getByText(t.backups.empty)).toBeTruthy();
  });

  it("puts a rollback first with its reason, and makes rollbacks and failures stand out", () => {
    render(UpdatesView, shown(rolledBack));
    expect(statusLine().textContent).toContain(t.status.rolledBack.title);
    expect(statusLine().textContent).toContain(rolledBack.history[0]!.reason!);
    const timeline = screen.getByRole("list", { name: t.history.label });
    expect(within(timeline).getAllByRole("listitem").map((entry) => entry.dataset.tone)).toEqual(["warning", "success", "danger", "success", "success", "success"]);
    expect(within(timeline).getByText(t.history.outcomes.failed!)).toBeTruthy();
    expect(within(timeline).getByText("The image could not be pulled: the registry answered 503.")).toBeTruthy();
    const backups = screen.getByRole("list", { name: t.backups.label });
    expect(within(backups).getByText(t.backups.failed)).toBeTruthy();
    expect(within(backups).getByText("The database dump stopped: no space left on the disk.")).toBeTruthy();
  });

  it("shows each backup with its sizes in units a person reads", () => {
    render(UpdatesView, shown(upToDate));
    expect(t.size(512)).toBe("512 bytes");
    expect(t.size(1_536)).toBe("1.5 KiB");
    expect(t.size(48_213_117)).toBe("46 MiB");
    expect(t.size(5 * 1024 ** 3)).toBe("5 GiB");
    const backups = screen.getByRole("list", { name: t.backups.label });
    expect(within(backups).getByText(t.backups.sizes("46 MiB", "7 MiB"))).toBeTruthy();
    expect(within(backups).getAllByText(t.backups.ok)).toHaveLength(2);
  });

  it("says when updates are managed elsewhere, and offers nothing to change", () => {
    render(UpdatesView, shown(elsewhere));
    expect(statusLine().textContent).toContain(t.elsewhere.title);
    expect(screen.queryAllByRole("button")).toHaveLength(0);
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.queryByRole("combobox")).toBeNull();
    expect(screen.queryByRole("list", { name: t.history.label })).toBeNull();
  });

  it("lets staff see everything and change nothing, naming the permission it needs", () => {
    render(UpdatesView, shown(staffSees));
    expect(screen.getByText(content.staffOnly.needs("service:manage"))).toBeTruthy();
    expect(screen.queryAllByRole("button")).toHaveLength(0);
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.getByRole("list", { name: t.notes.label })).toBeTruthy();
    expect(screen.getByRole("list", { name: t.history.label })).toBeTruthy();
  });

  it("saves a pinned version as the channel, keeping updates held or not as they are", async () => {
    const onset = vi.fn();
    render(UpdatesView, { ...shown(upToDate), onset });
    const user = userEvent.setup();
    expect(screen.queryByLabelText(t.controls.version)).toBeNull();
    await user.selectOptions(screen.getByLabelText(t.controls.channel), "tag");
    await user.type(screen.getByLabelText(t.controls.version), " v0.2.0 ");
    await user.click(button(t.controls.save));
    expect(onset).toHaveBeenCalledWith({ channel: "tag", tag: "v0.2.0", paused: false }, "channel");

    await user.selectOptions(screen.getByLabelText(t.controls.channel), "release");
    await user.click(button(t.controls.save));
    expect(onset).toHaveBeenLastCalledWith({ channel: "release", tag: null, paused: false }, "channel");
  });

  it("holds updates from the switch, leaving the channel as it is", async () => {
    const onset = vi.fn();
    render(UpdatesView, { ...shown(pinned), onset });
    await userEvent.setup().click(screen.getByRole("switch", { name: t.controls.hold }));
    expect(onset).toHaveBeenCalledWith({ channel: "tag", tag: "v0.2.0", paused: true }, "paused");
  });

  it("asks for Update now and Back up now", async () => {
    const onact = vi.fn();
    render(UpdatesView, { ...shown(newerReady), onact });
    const user = userEvent.setup();
    await user.click(button(t.acts.update_now.label));
    await user.click(button(t.acts.backup_now.label));
    expect(onact.mock.calls).toEqual([["update_now"], ["backup_now"]]);
  });

  it("confirms a rollback, naming the version it returns to and that the one running will not be tried again", async () => {
    const onact = vi.fn();
    render(UpdatesView, { ...shown(upToDate), onact });
    const user = userEvent.setup();
    expect(previousVersion(upToDate)?.revision).toBe("f2b68d381c8db39b4bb0762b945813d76298404d");

    await user.click(button(t.acts.roll_back.label));
    let dialog = screen.getByRole("dialog");
    expect(within(dialog).getByText(t.rollBack.title("f2b68d3"))).toBeTruthy();
    expect(dialog.textContent).toContain(t.rollBack.body("6028503", "f2b68d3", content.time(1_797_735_600)));
    expect(dialog.textContent).toContain("will not be tried again");
    await user.click(within(dialog).getByRole("button", { name: t.rollBack.cancel }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(onact).not.toHaveBeenCalled();

    await user.click(button(t.acts.roll_back.label));
    dialog = screen.getByRole("dialog");
    await user.click(within(dialog).getByRole("button", { name: t.rollBack.confirm }));
    expect(onact).toHaveBeenCalledWith("roll_back");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("names no version in the confirmation when the history does not reach one", () => {
    render(UpdatesView, { ...shown(neverRun), confirming: true });
    const dialog = screen.getByRole("dialog");
    expect(within(dialog).getByText(t.rollBack.titleUnknown)).toBeTruthy();
  });

  it("waits while a change is sent: that control says so, and every other waits", () => {
    render(UpdatesView, shown(newerReady, { busy: "update_now" }));
    expect(button(t.acts.update_now.busy).getAttribute("aria-busy")).toBe("true");
    expect((button(t.acts.backup_now.label) as HTMLButtonElement).disabled).toBe(true);
    expect((button(t.acts.roll_back.label) as HTMLButtonElement).disabled).toBe(true);
    expect((button(t.controls.save) as HTMLButtonElement).disabled).toBe(true);
    expect((screen.getByRole("switch", { name: t.controls.hold }) as HTMLButtonElement).disabled).toBe(true);
  });

  it("says an act is asked until the updater picks it up, and does not ask it twice", () => {
    render(UpdatesView, shown(asked));
    expect(screen.getByText(t.acts.update_now.asked)).toBeTruthy();
    expect(screen.getByText(t.acts.backup_now.asked)).toBeTruthy();
    expect((button(t.acts.update_now.label) as HTMLButtonElement).disabled).toBe(true);
    expect((button(t.acts.backup_now.label) as HTMLButtonElement).disabled).toBe(true);
    expect((button(t.acts.roll_back.label) as HTMLButtonElement).disabled).toBe(false);
  });

  it("says a channel was saved and that the updater picks it up", () => {
    render(UpdatesView, shown(pinned, { done: "channel" }));
    const saved = screen.getByText(t.controls.saved(t.pinnedTo("v0.2.0"))).closest<HTMLElement>("[role='status']");
    expect(saved?.textContent).toContain(t.controls.pickedUp);
  });

  it("shows a version the hub refuses at its field, in the hub's words", () => {
    const error = refused("invalid_tag", "v0.2 is not a version: write it as vX.Y.Z, such as v0.2.0.");
    render(UpdatesView, shown(pinned, { error: { change: "channel", error } }));
    const field = screen.getByLabelText(t.controls.version);
    expect(field.getAttribute("aria-invalid")).toBe("true");
    expect(screen.getByText(error.message)).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("shows a refused act beside it, in the hub's words", () => {
    const error = refused("nothing_to_roll_back", "No earlier version has run on this server.");
    render(UpdatesView, shown(neverRun, { error: { change: "roll_back", error } }));
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(t.refusals.nothing_to_roll_back?.title);
    expect(alert.textContent).toContain(error.message);
    expect(within(alert).queryByRole("link")).toBeNull();
  });

  it("says when reading again failed, and keeps what it showed with how old it is", () => {
    render(UpdatesView, shown(upToDate, { stale: new ApiError("hub_unreachable", "The service did not answer.", undefined, 0) }));
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(t.stale.title);
    expect(alert.textContent).toContain(t.stale.body(content.time(NOW)));
    expect(statusLine().textContent).toContain(t.status.current.title);
  });

  it("keeps a version being typed while the answer is read again, and follows a channel that changed", async () => {
    const { rerender } = render(UpdatesView, shown(upToDate));
    const user = userEvent.setup();
    await user.selectOptions(screen.getByLabelText(t.controls.channel), "tag");
    await user.type(screen.getByLabelText(t.controls.version), "v0.3.0");
    await rerender(shown({ ...upToDate, checked_at: upToDate.checked_at! + 15 }));
    expect((screen.getByLabelText(t.controls.channel) as HTMLSelectElement).value).toBe("tag");
    expect((screen.getByLabelText(t.controls.version) as HTMLInputElement).value).toBe("v0.3.0");
    await rerender(shown(pinned));
    expect((screen.getByLabelText(t.controls.version) as HTMLInputElement).value).toBe("v0.2.0");
  });

  it("moves the switch at once, and puts it back when the hub refuses", async () => {
    const { rerender } = render(UpdatesView, shown(upToDate));
    const hold = () => screen.getByRole("switch", { name: t.controls.hold });
    await userEvent.setup().click(hold());
    expect(hold().getAttribute("aria-checked")).toBe("true");
    await rerender(shown(upToDate, { busy: "paused" }));
    expect(hold().getAttribute("aria-checked")).toBe("true");
    await rerender(shown(upToDate, { error: { change: "paused", error: refused("updates_unavailable", "This service's updates are managed elsewhere.") } }));
    expect(hold().getAttribute("aria-checked")).toBe("false");
    expect(screen.getByRole("alert").textContent).toContain(t.refusals.updates_unavailable?.title);
  });

  it("asks for the updates again when it could not read them", async () => {
    const onretry = vi.fn();
    render(UpdatesView, { view: { kind: "refused", error: new ApiError("not_permitted", "Reading the updates needs a role with service:read.", t.paths.here, 403) }, onretry });
    expect(screen.getByRole("alert").textContent).toContain(t.refusals.not_permitted?.title);
    await userEvent.setup().click(button(content.retry));
    expect(onretry).toHaveBeenCalled();
  });

  it("has words for every refusal the updates endpoints declare", () => {
    for (const code of [...updatesGet.refusals, ...updatesSet.refusals, ...updatesAct.refusals]) {
      expect(t.refusals[code], code).toBeTruthy();
    }
  });

  it("names no product in its words, so one build serves any brand", () => {
    expect(words.toLowerCase()).not.toContain("devagotchi");
  });
});

describe("the state in one line", () => {
  it("puts the most pressing first", () => {
    expect(statusOf(elsewhere).kind).toBe("elsewhere");
    expect(statusOf(neverRun).kind).toBe("never");
    expect(statusOf(stale)).toEqual({ kind: "stale", since: stale.checked_at });
    expect(statusOf({ ...rolledBack, updater_stale: true }).kind).toBe("stale");
    expect(statusOf(rolledBack).kind).toBe("rolled_back");
    expect(statusOf({ ...upToDate, history: rolledBack.history.slice(2) }).kind).toBe("failed");
    expect(statusOf({ ...rolledBack, paused: true }).kind).toBe("rolled_back");
    expect(statusOf(held).kind).toBe("held");
    expect(statusOf(newerReady).kind).toBe("newer");
    expect(statusOf(upToDate).kind).toBe("current");
  });

  it("finds the version a rollback returns to in the history, never one a rollback undid", () => {
    expect(previousVersion(upToDate)?.revision).toBe("f2b68d381c8db39b4bb0762b945813d76298404d");
    expect(previousVersion(rolledBack)?.revision).toBe("f2b68d381c8db39b4bb0762b945813d76298404d");
    expect(previousVersion(neverRun)).toBeUndefined();
  });
});

describe("reading again", () => {
  let visibility: DocumentVisibilityState = "visible";
  beforeAll(() => {
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => visibility });
  });
  afterEach(() => {
    vi.useRealTimers();
    visibility = "visible";
  });
  afterAll(() => {
    delete (document as { visibilityState?: unknown }).visibilityState;
  });

  it("reads every 15 seconds while the page is visible, at once when it is seen again, and stops", () => {
    vi.useFakeTimers();
    const read = vi.fn();
    const stop = whileVisible(read, REREAD_EVERY_MS);
    expect(REREAD_EVERY_MS).toBe(15_000);
    vi.advanceTimersByTime(REREAD_EVERY_MS);
    expect(read).toHaveBeenCalledTimes(1);
    visibility = "hidden";
    vi.advanceTimersByTime(REREAD_EVERY_MS * 3);
    document.dispatchEvent(new Event("visibilitychange"));
    expect(read).toHaveBeenCalledTimes(1);
    visibility = "visible";
    document.dispatchEvent(new Event("visibilitychange"));
    expect(read).toHaveBeenCalledTimes(2);
    stop();
    vi.advanceTimersByTime(REREAD_EVERY_MS * 2);
    document.dispatchEvent(new Event("visibilitychange"));
    expect(read).toHaveBeenCalledTimes(2);
  });
});
