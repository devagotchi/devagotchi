"""Account-policy capabilities exercised against owned, disposable fixtures only."""
import http.server
import os
import subprocess
import sys
import threading
import uuid
from mcp_payload import payload


def check_system(call, rpc, cwd, git):
    page = call("search_files", {"path": cwd, "pattern": "lines.txt"})
    assert any(row["path"] == "lines.txt" for row in page["matches"]), page
    # A search session finds the same file, read on from its offset until it no longer runs.
    started = call("search_start", {"path": cwd, "pattern": "lines.txt", "page_size": 1})
    found, offset = list(started["matches"]), started["next_offset"]
    for _ in range(200):
        more = call("search_read", {"search_id": started["search_id"], "offset": offset})
        found += more["matches"]
        offset = more["next_offset"]
        if not more["running"] and offset == more["found"]:
            break
    assert any(row["path"] == "lines.txt" for row in found), found
    listed = call("search_list", {})
    assert any(s["search_id"] == started["search_id"] for s in listed["searches"]), listed
    stopped = call("search_stop", {"search_id": started["search_id"]})
    assert not stopped["running"], stopped
    config = call("get_config", {})
    changed = call("set_config_value", {"key": "max_concurrent", "value": config["max_concurrent"]})
    assert changed["max_concurrent"] == config["max_concurrent"], changed
    refused = rpc("tools/call", {"name": "set_config_value",
                                 "arguments": {"key": "allowedDirectories", "value": 1}})
    content = payload(refused.get("result", {}))
    assert content.get("code") == "setting_not_changeable" and "broker.json" in content.get("next", ""), refused

    child = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"],
                             stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        processes = call("list_processes", {"filter": "python", "max_results": 1000})
        assert any(p["pid"] == child.pid for p in processes["processes"]), processes
        killed = call("kill_process", {"pid": child.pid, "force": True})
        assert killed["pid"] == child.pid and killed["exited"], killed
        child.wait(timeout=5)
    finally:
        if child.poll() is None:
            child.kill()
            child.wait(timeout=5)

    class Page(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            body = b"probe-local-web"
            self.send_response(200)
            self.send_header("Content-Type", "text/plain")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        def log_message(self, *args):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Page)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        page = call("read_url", {"url": f"http://127.0.0.1:{server.server_port}/page"})
        assert page.get("text") == "probe-local-web" and page["status"] == 200, page
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)

    command = "Start-Sleep -Seconds 60" if os.name == "nt" else "sleep 60"
    started = call("operation_start", {"idempotency_key": str(uuid.uuid4()), "command": command,
                                      "deadline_ms": 90000, "interactive": {"mode": "terminal"}})
    operation = started["operation"]["operation_id"]
    try:
        resized = call("operation_resize", {"operation_id": operation, "cols": 100, "rows": 30})
        assert resized["operation_id"] == operation, resized
    finally:
        stopped = call("operation_cancel", {"operation_id": operation})
        settled = call("operation_wait", {"operation_id": operation, "timeout_ms": 30000})
        assert settled["state"] == "cancelled", (stopped, settled)
