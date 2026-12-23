"""What a Devagotchi tool answers, read as an AI client reads it.

Since the token economy's TOK2 (.ai/clients/archive/token-economy.md), every tool answer on both
surfaces (`devagotchi mcp` and a hub's /mcp) is one compact JSON text block and nothing else:
no `structuredContent`, and no tool declares an `outputSchema`. A refusal is `isError: true`
with its `{code, message}` in that same text block.
"""

import json


def payload(result):
    """The data of a `tools/call` result: its first text block read as JSON, or {} when it
    has none. `tests/mcp_protocol.py` holds the built adapter to sending nothing else; this
    also reads an older release's answer, whose text block held the same JSON."""
    result = result or {}
    content = result.get("content") or []
    if not content or content[0].get("type") != "text":
        return {}
    try:
        return json.loads(content[0]["text"])
    except ValueError:
        return {}
