"""The PDF, Excel and Word tools through `devagotchi mcp`, on a broker whose render child is the same binary
(`devagotchi render`) and whose font pack is the repository's (`documents.fonts_dirs`, set by
tests/e2e.py). Every file is made here, in the probe's own workspace."""
import os


def refusal(rpc, tool, arguments):
    """The structured refusal of a call that must fail as a tool error."""
    reply = rpc("tools/call", {"name": tool, "arguments": arguments})
    result = reply.get("result", {})
    assert result.get("isError"), reply
    return result.get("structuredContent", {})


def check_documents(call, rpc, cwd):
    path = os.path.join(cwd, "probe-report.pdf")
    made = call("write_pdf", {
        "path": path,
        "markdown": "# Probe report\n\nΚαλημέρα, Привет and plain Latin.\n\n- one\n- two\n",
        "title": "Probe",
    })
    assert made["created"] and made["pages"] == 1, made
    again = refusal(rpc, "write_pdf", {"path": path, "markdown": "x"})
    assert again.get("code") == "already_exists", again

    image = os.path.join(cwd, "probe-page.png")
    read = call("read_pdf", {"path": path, "page_image": {"page": 1, "into": image, "width": 200}})
    assert read["total_pages"] == 1 and read["title"] == "Probe", read
    text = " ".join(read["pages"][0]["text"].split())
    assert "Καλημέρα, Привет and plain Latin." in text, text
    assert read["sha256"] == made["sha256"], read
    assert read["page_image"]["width"] == 200, read
    shown = rpc("tools/call", {"name": "read_image", "arguments": {"path": image}})
    assert any(block.get("type") == "image" for block in shown["result"]["content"]), shown

    edited = call("edit_pdf", {
        "path": path,
        "operations": [
            {"op": "insert", "at": 1, "markdown": "# Cover"},
            {"op": "rotate", "pages": [2], "degrees": 90},
        ],
        "expected_sha256": read["sha256"],
    })
    assert edited["pages"] == 2 and not edited["created"], edited
    pages = call("read_pdf", {"path": path})["pages"]
    assert pages[0]["text"].split()[0] == "Cover", pages
    stale = refusal(rpc, "edit_pdf", {"path": path, "operations": [{"op": "delete", "pages": [1]}],
                                      "expected_sha256": read["sha256"]})
    assert stale.get("code") == "changed_since_read", stale
    check_workbooks(call, rpc, cwd)
    check_word(call, rpc, cwd)


def check_workbooks(call, rpc, cwd):
    path = os.path.join(cwd, "probe-book.xlsx")
    made = call("write_xlsx", {
        "path": path,
        "sheets": [
            {"name": "Totals", "rows": [["item", "total"], ["a", 2], ["b", "=B2*3"]]},
            {"name": "Notes", "rows": [["Καλημέρα, Привет"]]},
        ],
    })
    assert made["created"] and made["sheets"] == 2 and made["cells"] == 7, made
    again = refusal(rpc, "write_xlsx", {"path": path, "sheets": [{"name": "S"}]})
    assert again.get("code") == "already_exists", again

    read = call("read_xlsx", {"path": path, "values": "both"})
    assert [s["name"] for s in read["sheets"]] == ["Totals", "Notes"], read
    assert read["rows"].splitlines()[1] == "a,2", read
    assert read["formulas"] == [{"cell": "B3", "formula": "=B2*3"}], read
    assert read["sha256"] == made["sha256"], read

    edited = call("edit_xlsx", {"path": path, "range": "Totals!B2", "rows": [[5]],
                                "expected_sha256": read["sha256"]})
    assert edited["cells"] == 1 and not edited["created"], edited
    after = call("read_xlsx", {"path": path, "range": "Totals!A2:B2"})
    assert after["rows"] == "a,5", after
    stale = refusal(rpc, "edit_xlsx", {"path": path, "range": "Totals!B2", "rows": [[6]],
                                       "expected_sha256": read["sha256"]})
    assert stale.get("code") == "changed_since_read", stale
    past = refusal(rpc, "read_xlsx", {"path": path, "range": "Totals!XFE1"})
    assert past.get("code") == "document_limit" and "MAX_XLSX_COLUMNS" in past.get("message", ""), past


def check_word(call, rpc, cwd):
    path = os.path.join(cwd, "probe-report.docx")
    made = call("write_docx", {"path": path, "markdown": "# Report\n\nΚαλημέρα, Привет.\n\n1. one\n2. two\n"})
    assert made["created"], made
    again = refusal(rpc, "write_docx", {"path": path, "markdown": "# Again"})
    assert again.get("code") == "already_exists", again

    outline = call("read_docx", {"path": path})
    assert outline["parts"] == ["document"], outline
    assert [b["kind"] for b in outline["outline"]] == ["heading", "paragraph", "list_item", "list_item"], outline
    assert outline["outline"][1]["text"] == "Καλημέρα, Привет.", outline
    assert outline["sha256"] == made["sha256"], outline
    xml = call("read_docx", {"path": path, "mode": "xml", "offset": -3})
    assert xml["lines"].endswith("</w:document>\n"), xml

    edited = call("edit_docx", {"path": path, "old_xml": ">Report</w:t>", "new_xml": ">Summary</w:t>",
                                "expected_sha256": outline["sha256"]})
    assert edited["replacements"] == 1 and not edited["created"], edited
    text = call("read_docx", {"path": path, "mode": "text"})
    assert text["lines"].startswith("# Summary\n"), text
    stale = refusal(rpc, "edit_docx", {"path": path, "old_xml": ">Summary</w:t>", "new_xml": ">X</w:t>",
                                       "expected_sha256": outline["sha256"]})
    assert stale.get("code") == "changed_since_read", stale
    broken = refusal(rpc, "edit_docx", {"path": path, "old_xml": ">Summary</w:t>", "new_xml": ">X",
                                        "expected_sha256": edited["sha256"]})
    assert broken.get("code") == "document_damaged", broken
    missed = refusal(rpc, "edit_docx", {"path": path, "old_xml": ">Sumary</w:t>", "new_xml": ">X</w:t>",
                                        "expected_sha256": edited["sha256"]})
    assert missed.get("code") == "edit_mismatch" and "Summary" in missed.get("message", ""), missed

