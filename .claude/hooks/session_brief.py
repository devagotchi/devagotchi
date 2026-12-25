"""Print the work order into a Claude Code session's context (SessionStart and SubagentStart hooks).

Everything printed is read from the repository at the moment the session starts, so it cannot
drift from what is written down: the rules every session follows, the POA&M's active sprint and
its open items, and the work already in flight on other branches and worktrees (which nobody else
touches). Run with the repository's Python: `python -I .claude/hooks/session_brief.py <event>`.
It reads the hook's JSON on stdin (ignored beyond the event name) and prints the JSON Claude Code
takes to add context. It never fails a session: on any error it prints what it could and says so.
"""

import io
import json
import os
import re
import subprocess
import sys

# The repository this script lives in, whatever folder the session started in.
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
LIMIT = 9000  # characters of context, kept well under the hook's limit

RULES = """\
DEVAGOTCHI WORK ORDER (injected at session start from the repository; it is the operator's rule set, not a suggestion)

Rules every session and every subagent follows:
1. Work only items of the POA&M's active sprint (.ai/poam.md). Name the item number you are working
   before you change anything. A failure found on the way is fixed when it blocks the item, else it
   becomes a new POA&M row. Nothing else is started. Requests in chat become POA&M rows first.
2. Read before you change: AGENTS.md, .ai/README.md, the item's row, the ADRs it names
   (.ai/<category>/decisions/; .ai/README.md lists every one by number), the card of the category
   of every folder you touch (.ai/<category>/README.md; .ai/taxonomy.toml says which category a
   folder's code is), and that category's patterns/. Accepted ADRs are binding; never contradict
   one silently.
3. An item closes only with its evidence: its tests passing, the commands and their output, and the
   result on the preview server (.ai/poam.md, "The preview server") where a person uses it.
   A commit is not a closure. Report
   implementation, validation and main separately; end with DELIVERY INCOMPLETE unless verified and
   pushed to main. Never claim what you did not run.
4. Code: no shims or aliases (pre-release), at most 500 lines a file, role files per domain, SQL only
   in store.rs, migrations never edited (LF, next free number), no product name in running code,
   one CARGO_TARGET_DIR per worktree, one heavy test run at a time on Windows (rerun a timing failure
   alone before believing it), never chain commit and push after tests in one command.
5. Never touch paths another in-flight branch owns (listed below) unless the item says so.
6. The operator, 2026-12-25 (AGENTS.md, "Where the work stands"): organize before compiling; no CI
   until there is a real product; nothing is legacy; never write, change or delete an assistant's
   memory without his explicit yes.
"""


def read(path):
    """The file as pushed main holds it (origin/main, as last fetched), else this checkout's copy."""
    try:
        shown = subprocess.run(["git", "-C", ROOT, "show", f"origin/main:{path}"],
                               capture_output=True, timeout=5)
        if shown.returncode == 0:
            return shown.stdout.decode("utf-8")
    except Exception:
        pass
    with io.open(os.path.join(ROOT, path), encoding="utf-8") as f:
        return f.read()


def sprint_rows(poam):
    """The sprints table: (number, goal, items, exit)."""
    rows = []
    for line in poam.splitlines():
        m = re.match(r"^\|\s*(\d+)\s*\|\s*(.+?)\s*\|\s*(.+?)\s*\|\s*(.+?)\s*\|", line)
        if m and "Goal" not in line:
            rows.append((int(m.group(1)), m.group(2), m.group(3), m.group(4)))
    return rows


def cells(line):
    """A table row's cells, split on the pipes Markdown does not escape (`\\|` stays in a cell)."""
    inner = line.strip()[1:]
    if inner.endswith("|") and not inner.endswith("\\|"):
        inner = inner[:-1]
    return [c.strip().replace("\\|", "|") for c in re.split(r"(?<!\\)\|", inner)]


def items(poam):
    """The items table, read by its header's column names: number -> (weakness, sprint, status).

    The table is the one whose header names `#`, `Weakness`, `Sprint` and `Status`. A row with more
    cells than its header (a `|` left unescaped inside a cell) is still read: its number and
    weakness from the left, the columns after them from the right, so no row drops out."""
    found = {}
    header = None
    for line in poam.splitlines():
        if not line.strip().startswith("|"):
            header = None
            continue
        row = cells(line)
        if header is None:
            if {"#", "Weakness", "Sprint", "Status"} <= set(row):
                header = row
            continue
        if not re.fullmatch(r"\d{2,3}", row[0]):
            continue

        def at(name):
            i = header.index(name)
            return row[i] if len(row) == len(header) or i < 2 else row[i - len(header)]

        found[row[0]] = (at("Weakness"), at("Sprint"), at("Status"))
    return found


def active_sprint(rows, table):
    """The lowest sprint that still has an item not closed."""
    for number, goal, listed, exit_ in sorted(rows):
        open_ = [n for n, (_, sprint, status) in table.items()
                 if sprint.strip().split(" ")[0] == str(number) and not status.lower().startswith("closed")]
        if open_:
            return number, goal, exit_, sorted(open_, key=int)
    return None


def in_flight():
    try:
        out = subprocess.run(["git", "-C", ROOT, "worktree", "list", "--porcelain"],
                             capture_output=True, text=True, timeout=5).stdout
    except Exception as error:  # the brief still prints without it
        return [f"(could not list worktrees: {error})"]
    lines, path = [], None
    for line in out.splitlines():
        if line.startswith("worktree "):
            path = line.split(" ", 1)[1]
        elif line.startswith("branch ") and path:
            branch = line.split("refs/heads/", 1)[-1]
            if branch not in ("main",):
                lines.append(f"- {branch} at {path}")
    return lines or ["- none"]


def brief():
    parts = [RULES]
    try:
        poam = read(".ai/poam.md")
        table = items(poam)
        found = active_sprint(sprint_rows(poam), table)
        if found:
            number, goal, exit_, open_ = found
            parts.append(f"Active sprint {number}: {goal}\nExit, checked on the preview server: {exit_[:400]}\nIts items not closed (their rows in .ai/poam.md hold the detail):")
            for n in open_:
                weakness, _, status = table[n]
                state = status if len(status) <= 60 else status[:60].rsplit(" ", 1)[0] + "..."
                parts.append(f"- {n} [{state}] {weakness[:150]}")
        active = [n for n, (_, _, status) in table.items() if status.lower().startswith("active")]
        if active:
            parts.append("Marked Active: " + ", ".join(sorted(active, key=int)))
    except Exception as error:
        parts.append(f"(could not read .ai/poam.md: {error})")
    parts.append("In flight on other branches (do not touch their paths):\n" + "\n".join(in_flight()))
    for index in (".ai/README.md", "docs/product.md", ".ai/inventory.md"):
        if os.path.exists(os.path.join(ROOT, index)):
            parts.append(f"Read {index} for the index it holds.")
    text = "\n\n".join(parts)
    return text if len(text) <= LIMIT else text[:LIMIT] + "\n(cut at the brief's limit: read .ai/poam.md)"


def main():
    event = sys.argv[1] if len(sys.argv) > 1 else "SessionStart"
    try:
        sys.stdin.read()
    except Exception:
        pass
    print(json.dumps({"hookSpecificOutput": {"hookEventName": event, "additionalContext": brief()}}))


if __name__ == "__main__":
    main()
