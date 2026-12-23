"""The hub's own log, as a browser test reads it after its session (POA&M 194): the JSON lines a
hub writes a file a day under `<state>/logs`, one `act` line for each thing a person did that
changed state, with its kind, the ids involved and, inside a request, its id."""

import json
from pathlib import Path

# What a claim and its session do: the claim, the master account, an invite made and used, the
# second person's account, sessions opened and the sign-up rule changed.
SESSION = {"account.claimed", "account.master_made", "invite.made", "invite.used",
           "account.created", "session.opened", "flags.changed"}
# Those done in a request of their own, whose lines carry its id.
IN_A_REQUEST = {"invite.made", "invite.used", "flags.changed", "session.opened"}


def acts_in(state: Path) -> list:
    """The `act` lines of the hub's log files under `state`."""
    lines = []
    for file in sorted((state / "logs").glob("hub*.jsonl")):
        for line in file.read_text(encoding="utf-8", errors="replace").splitlines():
            try:
                entry = json.loads(line)
            except ValueError:
                continue
            if entry.get("message") == "act":
                lines.append(entry)
    return lines


def acts_logged(state: Path, until) -> list:
    """Wait for every kind of `SESSION` in the log, then hold the lines to the rules: those done in
    a request carry its id, and no line holds an email address. The kinds seen, in order."""
    acts = until(lambda: (lambda found: found if SESSION <= {a["kind"] for a in found} else None)(
        acts_in(state)), f"the log's act lines: {sorted(SESSION)}")
    with_id = {a["kind"] for a in acts if str(a.get("request_id", "")).startswith("r-")}
    assert IN_A_REQUEST <= with_id, f"act lines without their request id: {sorted(IN_A_REQUEST - with_id)}"
    assert not any("@example." in json.dumps(a) for a in acts), "an email address reached the log"
    return sorted({a["kind"] for a in acts})
