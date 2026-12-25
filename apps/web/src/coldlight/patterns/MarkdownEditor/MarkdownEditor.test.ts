import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./MarkdownEditor.svelte?raw";
import MarkdownEditor from "./MarkdownEditor.svelte";
import { meta, type MarkdownEditorWords } from "./MarkdownEditor.variants.ts";

const words: MarkdownEditorWords = { tabs: "Text: write or preview", write: "Write", preview: "Preview", drawing: "Drawing…", empty: "Nothing yet." };

describe("MarkdownEditor", () => {
  it("writes in a labelled text area, its hint and its problem described by it", () => {
    render(MarkdownEditor, { label: "Text", hint: "Markdown.", error: "Close the code block.", value: "Hello", words });
    const area = screen.getByRole("textbox", { name: "Text" });
    expect((area as HTMLTextAreaElement).value).toBe("Hello");
    expect(area.getAttribute("aria-invalid")).toBe("true");
    expect(area.getAttribute("aria-describedby")?.split(" ")).toHaveLength(2);
  });

  it("asks the engine to draw the text when Preview is chosen, and shows the HTML it gave", async () => {
    const onpreview = vi.fn();
    const { rerender } = render(MarkdownEditor, { label: "Text", value: "**hi**", words, onpreview });
    expect(onpreview).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("tab", { name: "Preview" }));
    expect(onpreview).toHaveBeenCalledWith("**hi**");
    await rerender({ label: "Text", value: "**hi**", words, onpreview, busy: true });
    expect(screen.getByRole("status").textContent).toBe("Drawing…");
    expect(screen.getByRole("region").getAttribute("aria-busy")).toBe("true");
    await rerender({ label: "Text", value: "**hi**", words, onpreview, busy: false, html: "<p><strong>hi</strong></p>" });
    expect(screen.getByRole("region").querySelector("strong")?.textContent).toBe("hi");
    expect(onpreview).toHaveBeenCalledTimes(1);
  });

  it("says there is nothing to preview for an empty text", async () => {
    render(MarkdownEditor, { label: "Text", value: " ", words });
    await userEvent.click(screen.getByRole("tab", { name: "Preview" }));
    expect(screen.getByText("Nothing yet.")).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
