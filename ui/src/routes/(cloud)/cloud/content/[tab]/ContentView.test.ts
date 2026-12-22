import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../../../api/call.ts";
import { contentList, contentSave } from "../../../../../api/generated/content.ts";
import { words as t } from "./content.ts";
import ContentView from "./ContentView.svelte";
import { draft, empty, filesOnly, full, howTo, previewProblems, staffSees, welcome } from "./fixtures.ts";
import { atFrom, blank, cleaned, filled, rowsOf, slugFrom, tagsFrom } from "./state.ts";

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

const shown = { kind: "shown" as const, answer: full };

describe("ContentView", () => {
  it("lists a tab's own kinds with their state, and how many are on the site", () => {
    render(ContentView, { tab: "posts", view: shown });
    const table = screen.getByRole("table");
    const titles = within(table).getAllByRole("rowheader").map((cell) => cell.textContent?.trim());
    expect(titles).toEqual(["What comes this winter", "Version 1.2.0", "Welcome to the blog"]);
    expect(within(table).getByText(t.status.draft)).toBeTruthy();
    expect(within(table).getByText(t.status.scheduled)).toBeTruthy();
    expect(screen.getByText(t.count(1, 3))).toBeTruthy();
    expect(screen.getByRole("button", { name: t.newOf.post })).toBeTruthy();
    expect(screen.getByRole("button", { name: t.newOf.changelog })).toBeTruthy();
  });

  it("opens a row in its form, its kind's own fields and nothing another kind has", async () => {
    const onopen = vi.fn();
    render(ContentView, { tab: "guides", view: shown, onopen });
    await userEvent.click(screen.getByRole("button", { name: "Connect Claude" }));
    expect(onopen).toHaveBeenCalledWith({ item: howTo.item, was: { section: "guides", slug: "connect-claude" } });
    const { unmount } = render(ContentView, { tab: "guides", view: { ...shown, open: { item: howTo.item, was: { section: "guides", slug: "connect-claude" } } } });
    expect(screen.getAllByRole("group", { name: t.form.fields.steps.label })).toHaveLength(1);
    expect(screen.getAllByRole("group", { name: t.form.step.legend(2) })).toHaveLength(1);
    expect(screen.getByRole("textbox", { name: t.form.video.youtube })).toBeTruthy();
    expect(screen.queryByRole("textbox", { name: t.form.fields.release.label })).toBeNull();
    expect(screen.getByText(t.video.title)).toBeTruthy();
    unmount();
  });

  it("shows each problem of the hub's last check at its field", () => {
    const error = new ApiError("invalid_item", "Fix these first; nothing was saved. title: Write the title.", "/cloud/content/posts", 400);
    render(ContentView, {
      tab: "posts",
      view: { ...shown, open: { item: { ...draft.item, title: "" }, was: { section: "blog", slug: "winter-plans" } }, preview: previewProblems, error: { change: "save", error } },
    });
    const title = screen.getByRole("textbox", { name: t.form.fields.title.label });
    expect(title.getAttribute("aria-invalid")).toBe("true");
    expect(screen.getByText("Write the title.")).toBeTruthy();
    expect(screen.getByText(t.form.problems(2))).toBeTruthy();
    expect(screen.getByText(t.refusals.invalid_item!.title)).toBeTruthy();
  });

  it("sends the form's item cleaned, a new one with no item it changes", async () => {
    const onsave = vi.fn();
    render(ContentView, { tab: "posts", view: { ...shown, open: { item: blank("post"), was: null } }, onsave });
    await userEvent.type(screen.getByRole("textbox", { name: t.form.fields.title.label }), "Hello World");
    expect((screen.getByRole("textbox", { name: t.form.fields.slug.label }) as HTMLInputElement).value).toBe("hello-world");
    await userEvent.type(screen.getByRole("textbox", { name: t.form.fields.tags.label }), "news, launch");
    await userEvent.click(screen.getByRole("button", { name: t.form.saveNew }));
    expect(onsave).toHaveBeenCalledTimes(1);
    const [sent] = onsave.mock.calls[0]!;
    expect(sent.was).toBeNull();
    expect(sent.item.slug).toBe("hello-world");
    expect(sent.item.tags).toEqual(["news", "launch"]);
    expect(sent.item.release).toBeNull();
  });

  it("publishes, schedules and deletes only once confirmed", async () => {
    const onpublish = vi.fn();
    const ondelete = vi.fn();
    const was = { section: "blog" as const, slug: "winter-plans" };
    render(ContentView, { tab: "posts", view: { ...shown, open: { item: draft.item, was } }, onpublish, ondelete });
    await userEvent.click(screen.getByRole("button", { name: t.form.publish }));
    expect(onpublish).toHaveBeenCalledWith(was, null);
    await userEvent.click(screen.getByRole("button", { name: t.form.delete }));
    expect(ondelete).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: t.form.confirm.yes }));
    expect(ondelete).toHaveBeenCalledWith(was);
  });

  it("offers a site's own edited item its file back, and staff without content:manage no change", () => {
    const { unmount } = render(ContentView, { tab: "guides", view: { ...shown, open: { item: howTo.item, was: { section: "guides", slug: "connect-claude" } } } });
    expect(screen.getByRole("button", { name: t.form.restore })).toBeTruthy();
    unmount();
    render(ContentView, { tab: "posts", view: { kind: "shown", answer: staffSees } });
    expect(screen.queryByRole("button", { name: t.newOf.post })).toBeNull();
    expect(screen.getByText(t.viewOnly.title)).toBeTruthy();
  });

  it("says a hub that keeps nothing serves the site's files, and an empty tab says what fills it", () => {
    const { unmount } = render(ContentView, { tab: "posts", view: { kind: "shown", answer: filesOnly } });
    expect(screen.getByText(t.notStored.title)).toBeTruthy();
    expect(screen.queryByRole("button", { name: t.newOf.post })).toBeNull();
    unmount();
    render(ContentView, { tab: "videos", view: { kind: "shown", answer: empty } });
    expect(screen.getByText(t.tabs.videos.empty.title)).toBeTruthy();
  });

  it("says what a change recorded, and a refused read can be tried again", async () => {
    const { unmount } = render(ContentView, { tab: "posts", view: { ...shown, done: { change: "publish", recorded: "Published the post blog/welcome" } } });
    expect(screen.getByText("Published the post blog/welcome")).toBeTruthy();
    unmount();
    const onretry = vi.fn();
    render(ContentView, { tab: "posts", view: { kind: "refused", error: new ApiError("issuer_unavailable", "Down.", undefined, 503) }, onretry });
    await userEvent.click(screen.getByRole("button", { name: t.retry }));
    expect(onretry).toHaveBeenCalled();
  });
});

describe("the content screen's rules", () => {
  it("lists each tab's kinds, cleans what a kind does not have, and reads tags, slugs and times", () => {
    expect(rowsOf(full, "help").map((row) => row.item.slug)).toEqual(["add-a-machine"]);
    const post = cleaned(full, filled({ ...welcome.item, release: "1.0", steps: howTo.item.steps, share_image: " " }));
    expect(post.release).toBeNull();
    expect(post.steps).toEqual([]);
    expect(post.share_image).toBeNull();
    expect(tagsFrom(" a, ,b ")).toEqual(["a", "b"]);
    expect(slugFrom("Hello, World! Ça va?")).toBe("hello-world-ca-va");
    expect(atFrom("")).toBeNull();
    expect(atFrom("2026-12-24T09:00")).toMatch(/^2026-12-2\dT\d\d:\d\d:00Z$/);
  });

  it("has a title for every refusal the content endpoints declare", () => {
    for (const code of [...contentList.refusals, ...contentSave.refusals]) expect(t.refusals[code], code).toBeTruthy();
  });
});
