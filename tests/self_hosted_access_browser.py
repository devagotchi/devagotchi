"""Real owner UI and public API setup for the self-hosted command journey.

No database seeding or test-only authorization: the owner binds the OAuth client,
acknowledges the current native-execution risks, then approves the agent's request.
"""

import re
from mcp_payload import payload


def grant_command_access(page, ai, machine: str) -> str:
    url = ai.hub
    # The person's own approved client runs on their own machine as them (operator,
    # 2026-12-11, #384); bound to a registered agent below, it needs a grant.
    own = ai.tool("run", {"machine": machine, "command": "echo as-the-person"})
    assert not own.get("isError") and payload(own)["output"].strip() == "as-the-person", own

    page.goto(f"{url}/app/agents/new")
    page.locator("input[name=id]").fill("phone-agent")
    page.locator("input[name=name]").fill("Phone agent")
    page.locator("form[action='/app/agents'] button[type=submit]").click()
    page.wait_for_url(re.compile(r".*/app/agents/phone-agent\?.*"))
    binding = page.locator("form[action='/app/agents/phone-agent/oauth']").filter(
        has=page.locator(f"input[name=client][value='{ai.client}']"))
    binding.locator("input[name=enabled]").check()
    binding.locator("button[type=submit]").click()
    assert "Currently assigned to: phone-agent (Enabled)" in page.inner_text("main")
    denied = ai.tool("run", {"machine": machine, "command": "echo not-authorized"})
    assert denied.get("isError") and payload(denied)["code"] == "grant_required", denied

    def get(path):
        response = page.request.get(url + path)
        assert response.ok, (path, response.status, response.text())
        return response.json()

    settings = get("/api/v1/access-settings")
    risks = {row["id"]: row for row in get("/api/v1/risks")["rows"]}
    policy = page.request.put(
        f"{url}/api/v1/sandbox-policies",
        headers={"Origin": url, "Idempotency-Key": "phone-native-policy"},
        data={"version": 0, "allowed": True, "expires_at": None,
              "acknowledged": [{"id": rid, "version": risks[rid]["version"]}
                               for rid in settings["unsandboxed_risk_ids"]]},
    )
    assert policy.ok, (policy.status, policy.text())

    requested = ai.tool("request_access", {
        "request_id": "phone-command-access", "machine": machine,
        "selection": {"kind": "items", "items": [
            {"capability": "exec", "sandbox_level": "unsandboxed", "selector": {}}]},
        "duration": "1h", "reason": "Run the owner's phone acceptance command on this test machine.",
    })
    assert not requested.get("isError"), requested
    group = payload(requested)["result"]
    assert len(group["request_ids"]) == 1, group
    page.goto(f"{url}/app/access/requests/{group['request_ids'][0]}")
    assert "Phone agent" in page.inner_text("main"), page.inner_text("main")
    page.locator("button[name=action][value=approve]").click()
    approved = ai.tool("wait_for_access", {"request_id": group["group_id"], "timeout_s": 0})
    assert not approved.get("isError"), approved
    assert payload(approved)["status"] == "approved", approved
    print("PASS the person's own client ran; bound to a registered agent it was refused until the owner approved")
    identity = payload(ai.tool("whoami"))
    assert identity["agent"] == f"@agent:{identity['subject']}:phone-agent", identity
    return identity["agent"]
