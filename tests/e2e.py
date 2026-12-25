#!/usr/bin/env python3
"""End to end on this machine with the built binaries: broker, stdio adapter, hub, link.

    python tests/e2e.py --bin-dir target/debug

Starts `devagotchi broker run` with a fresh private state directory and a workspace that grants
only git, drives it through `devagotchi mcp` over stdio (tests/adapter_probe.py), then starts
`devagotchi hub serve` in dev-token mode with two routes to that broker: `local` over IPC and
`remote` over the machine link, and one project board on this host. It drives the local
route over Streamable HTTP MCP (tests/hub_probe.py), works the board as three
subscriptions would (tests/board_probe.py), then the link's whole life: not enrolled at first, a one-time
code that works once, `devagotchi link run`, the same probe through the link, offline when
the link stops, back after it restarts, and a revoke that closes it and makes it exit 2.
Last, Shippin sign-in: a hub in `nomen` mode against a fake Nomen (tests/nomen_probe.py),
and people signing in with a browser to see their machines (tests/web_probe.py).
Linux uses a Unix socket, Windows a named pipe. Exit 0 only when every step passes.
The solo journey from the install line on (tests/first_connect.py) is the e2e job's own step,
after this one: its hub needs a database of its own, and its machine a throwaway home.
"""
import argparse
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
EXE = ".exe" if os.name == "nt" else ""

parser = argparse.ArgumentParser()
parser.add_argument("--bin-dir", required=True, type=Path)
parser.add_argument("--keep", action="store_true", help="keep the work directory")
# Two builds of this commit, DEVAGOTCHI_BUILD=ci-a and ci-b: machine_update takes a machine
# from one to the other (tests/machine_update_probe.py --installer none; Linux).
parser.add_argument("--update-builds", nargs=2, type=Path, metavar=("DIR_A", "DIR_B"))
parser.add_argument("--clickhouse-container", default=None,
                    help="a ClickHouse container this run may stop and start (tests/analytics_probe.py); "
                         "the hub exports to DEVAGOTCHI_CLICKHOUSE_URL")
parser.add_argument("--no-hub", action="store_true",
                    help="only the broker and the stdio adapter: a machine without a Postgres for the hub")
args = parser.parse_args()
bins = args.bin_dir.resolve()
devagotchi = bins / f"devagotchi{EXE}"
if not devagotchi.is_file():
    sys.exit(f"missing binary: {devagotchi} (cargo build --locked --bins)")
# One binary, nested verbs: each role is the same executable with its command in front.
broker_cmd = [str(devagotchi), "broker", "run"]
adapter_cmd = [str(devagotchi), "mcp"]
hub_cmd = [str(devagotchi), "hub"]
link_cmd = [str(devagotchi), "link"]

git = shutil.which("git")
if not git:
    sys.exit("git not found on PATH")
# The hub keeps accounts and boards in Postgres (ADR 0001); every hub this run starts
# reads the database from this variable. A password may travel in it: it is the secret store.
storage = os.environ.get("DEVAGOTCHI_HUB_STORAGE_URL", "")
if not args.no_hub and not storage.startswith(("postgres://", "postgresql://")):
    sys.exit("set DEVAGOTCHI_HUB_STORAGE_URL to an empty Postgres database the hubs may fill "
             "(for example postgres://postgres@127.0.0.1:55432/e2e); the hub does not serve from SQLite")
# A project's standalone board (`devagotchi board init`) is in Postgres too (ADR 0005): the
# same database, under the local tenant, which is none of the hubs' tenants.
if storage:
    os.environ.setdefault("DEVAGOTCHI_BOARD_STORAGE_URL", storage)
git = os.path.realpath(git)

# Resolved: on macOS the temp folder is under /var, a symbolic link to /private/var, and the
# broker refuses a state directory with a symbolic-link ancestor (services/machines/ipc/src/unix.rs).
work = Path(tempfile.mkdtemp(prefix="dvg-e2e-")).resolve()
workspace = work / "workspace"
workspace.mkdir()
state = work / "broker-state"          # created by the broker itself, privately
config = work / "broker.json"
config.write_text(json.dumps({
    "workspace": str(workspace),
    "allowed_executables": [git],
    "output_limit_bytes": 262144,
    "max_operations": 64,
    "max_concurrent": 4,
}))
# A second broker under the `account` policy: it takes `command` lines, which `run` needs.
account_workspace = work / "account-workspace"
account_workspace.mkdir()
account_state = work / "account-state"
account_config = work / "account-broker.json"
account_config.write_text(json.dumps({
    "workspace": str(account_workspace),
    "exec_policy": "account",
    "output_limit_bytes": 262144,
    "max_operations": 64,
    "max_concurrent": 4,
}))
processes = []


def start(argv, ready_marker, name):
    """Start a process, return (process, ready line). stderr is echoed with a prefix."""
    process = subprocess.Popen(argv, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    processes.append(process)
    ready = {}
    event = threading.Event()

    def pump():
        for line in process.stderr:
            line = line.rstrip()
            print(f"  [{name}] {line}", flush=True)
            if ready_marker in line and "line" not in ready:
                ready["line"] = line
                event.set()
        event.set()

    threading.Thread(target=pump, daemon=True).start()
    if not event.wait(30) or "line" not in ready:
        sys.exit(f"{name} did not become ready (exit {process.poll()})")
    return process, ready["line"]


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def run_probe(argv, label, timeout=120):
    print(f"--- {label}", flush=True)
    result = subprocess.run([sys.executable, *argv], timeout=timeout)
    print(f"--- {label}: exit {result.returncode}", flush=True)
    return result.returncode == 0


def run_cmd(argv, label, expect=0, env=None):
    """Run a one-shot command; stderr echoed, stdout returned. True when it exits `expect`."""
    print(f"--- {label}", flush=True)
    result = subprocess.run([str(a) for a in argv], capture_output=True, text=True, timeout=60,
                            env={**os.environ, **(env or {})}, stdin=subprocess.DEVNULL)
    for line in result.stderr.splitlines():
        print(f"  [{label}] {line}", flush=True)
    ok = result.returncode == expect
    print(f"--- {label}: exit {result.returncode}" + ("" if ok else f" (expected {expect})"), flush=True)
    return ok, result.stdout.strip()


class SkipRest(Exception):
    """Raised after the adapter probes under --no-hub: the rest needs the hub."""


ok = False
try:
    print(f"work dir {work}; git {git}", flush=True)
    broker, ready = start([*broker_cmd, "--state-dir", str(state), "--config", str(config)], "ready:", "broker")
    endpoint = ready.split("ready:", 1)[1].strip()
    print(f"broker endpoint {endpoint}", flush=True)
    _, ready = start([*broker_cmd, "--state-dir", str(account_state), "--config", str(account_config)], "ready:", "account broker")
    account_endpoint = ready.split("ready:", 1)[1].strip()

    protocol_ok = run_probe([str(HERE / "mcp_protocol.py"), "--devagotchi", str(devagotchi),
                             "--socket", str(work / "unused-endpoint")], "stdio protocol and complete catalog")
    adapter_ok = protocol_ok and run_probe(
        [str(HERE / "adapter_probe.py"), endpoint, "--adapter", *adapter_cmd, "--git", git, "--cwd", str(workspace)],
        "stdio adapter probe",
    )
    # The same adapter against a broker that runs as its account, as a person's own does.
    adapter_ok = run_probe(
        [str(HERE / "adapter_probe.py"), account_endpoint, "--adapter", *adapter_cmd, "--git", git,
         "--cwd", str(account_workspace), "--account"],
        "stdio adapter probe (account)",
    ) and adapter_ok
    if args.no_hub:
        print("--- hub, board, link, Nomen, web and OAuth probes: skipped (--no-hub)", flush=True)
        ok = adapter_ok
        raise SkipRest

    token = "e2e-dev-token-" + os.urandom(12).hex()
    # The board's subjects: a person, two agents, and one token that holds no board.
    board_tokens = {who: f"e2e-{who}-" + os.urandom(12).hex() for who in ("claude", "codex", "reader")}
    # Three people with no grants: alice and bob in one org, carol in another (B13). A dev
    # token's subject names its org after an @.
    org_tokens = {who: f"e2e-{who}-" + os.urandom(12).hex() for who in ("alice", "bob", "carol")}
    org_of = {"alice": "e2e-acme", "bob": "e2e-acme", "carol": "e2e-other"}
    tokens = work / "tokens.json"
    tokens.write_text(json.dumps({token: "e2e-operator",
                                  **{t: f"e2e-{who}" for who, t in board_tokens.items()},
                                  **{t: f"e2e-{who}@{org_of[who]}" for who, t in org_tokens.items()}}))
    if os.name != "nt":
        tokens.chmod(0o600)
    # One project's board on the hub's host, initialised the way an operator would.
    project_dir = work / "board-project"
    project_dir.mkdir()
    board_init, _ = run_cmd([devagotchi, "board", "init", "--dir", project_dir, "--project", "e2e-board", "--agents-md"], "board init")
    port = free_port()
    # A signal sink nothing listens on until tests/signals_probe.py does, last: every probe
    # before it works the hub with its sink down (docs/signals.md). Its token and secret
    # reach the hub through its environment, named in the config, never in it.
    sink_port = free_port()
    os.environ["E2E_SIGNAL_TOKEN"] = "e2e-signal-token-" + os.urandom(12).hex()
    os.environ["E2E_SIGNAL_SECRET"] = "e2e-signal-secret-" + os.urandom(12).hex()
    hub_config = work / "hub.json"
    hub_config.write_text(json.dumps({
        "listen": f"127.0.0.1:{port}",
        "public_url": f"http://127.0.0.1:{port}",
        "auth": {"mode": "dev", "tokens_file": str(tokens)},
        "brokers": [{"name": "local", "socket": endpoint}, {"name": "remote", "link": True},
                    {"name": "account", "socket": account_endpoint}],
        "boards": [{"project": "e2e-board"}],
        "account_boards": {"unlimited": ["e2e-operator"]},
        "signals": {"sinks": [{"name": "e2e", "url": f"http://127.0.0.1:{sink_port}/signals",
                               "token_env": "E2E_SIGNAL_TOKEN", "secret_env": "E2E_SIGNAL_SECRET",
                               "fields": "metadata"}]},
        "grants": [
            {"subject": "e2e-operator", "brokers": ["local", "remote", "account"], "boards": ["e2e-board"], "human": True},
            {"subject": "e2e-claude", "boards": ["e2e-board"]},
            {"subject": "e2e-codex", "boards": ["e2e-board"]},
            {"subject": "e2e-reader", "brokers": ["local"]},
        ],
    }))
    hub_state = work / "hub-state"
    hub_url = f"http://127.0.0.1:{port}"
    start([*hub_cmd, "serve", "--state-dir", str(hub_state), "--config", str(hub_config)], "ready:", "hub")
    probe = [str(HERE / "hub_probe.py"), hub_url, "--token", token, "--git", git, "--cwd", str(workspace)]
    hub_ok = run_probe(probe + ["--broker", "local", "--run-broker", "account", "--run-dir", str(account_workspace.resolve())],
                       "hub probe")
    board_ok = board_init and run_probe(
        [str(HERE / "board_probe.py"), hub_url, "--project", "e2e-board", "--dir", str(project_dir),
         "--devagotchi", str(devagotchi), "--tokens", f"operator={token}",
         *[f"{who}={t}" for who, t in board_tokens.items()],
         *[f"{who}={t}" for who, t in org_tokens.items()]],
        "board probe: three subscriptions, one board",
    )
    # The export of board events to ClickHouse (R1 step 9), when a ClickHouse container
    # this run may stop and start is named (CI: Linux; the hub reads DEVAGOTCHI_CLICKHOUSE_*).
    if args.clickhouse_container and os.environ.get("DEVAGOTCHI_CLICKHOUSE_URL"):
        analytics_ok = run_probe(
            [str(HERE / "analytics_probe.py"), hub_url, "--token", token, "--project", "e2e-board",
             "--clickhouse", os.environ["DEVAGOTCHI_CLICKHOUSE_URL"],
             "--user", os.environ.get("DEVAGOTCHI_CLICKHOUSE_USER", "devagotchi"),
             "--database", os.environ.get("DEVAGOTCHI_CLICKHOUSE_DATABASE", "devagotchi"),
             "--container", args.clickhouse_container],
            "analytics probe: ClickHouse down and back, every event once", 400,
        )
    else:
        print("--- analytics probe: skipped (needs --clickhouse-container and DEVAGOTCHI_CLICKHOUSE_URL)", flush=True)
        analytics_ok = True
    orgs_ok = run_probe(
        [str(HERE / "orgs_fixture.py"), "--devagotchi", str(devagotchi), "--shared", "e2e-board"],
        "orgs probe: an organisation, its roles, and a change that holds from the next call",
    )

    # The signal sink, down until now: the hub said so and kept serving; listening, it gets
    # every board, tenant and audit signal once, signed, without data (docs/signals.md).
    signals_ok = run_probe(
        [str(HERE / "signals_probe.py"), hub_url, "--port", str(sink_port),
         "--token", os.environ["E2E_SIGNAL_TOKEN"], "--secret", os.environ["E2E_SIGNAL_SECRET"]],
        "signals probe: a sink down and then listening, every signal once", 300,
    )

    # The machine link: the same broker, reached the way a Windows PC would reach the hub.
    link_state = work / "link-state"
    steps = []
    steps.append(run_probe(probe + ["--broker", "remote", "--expect-error", "not_enrolled"], "linked broker before enrollment"))
    enrolled, code = run_cmd([*hub_cmd, "enroll", "--state-dir", hub_state, "--device", "remote"], "hub enroll")
    steps.append(enrolled and code.startswith("dvg-"))
    # The code travels in the environment, never on a command line other users can read.
    enroll = [*link_cmd, "enroll", "--hub", hub_url, "--device", "remote", "--broker", endpoint]
    code_env = {"DEVAGOTCHI_ENROLL_CODE": code}
    steps.append(run_cmd(enroll + ["--state-dir", link_state], "link enroll", env=code_env)[0])
    steps.append(run_cmd(enroll + ["--state-dir", work / "second-machine"], "link enroll with a spent code", expect=2, env=code_env)[0])
    link, _ = start([*link_cmd, "run", "--state-dir", str(link_state)], "ready:", "link")
    steps.append(run_probe(probe + ["--broker", "remote"], "hub probe through the link"))
    link.terminate()
    link.wait(10)
    steps.append(run_probe(probe + ["--broker", "remote", "--expect-error", "broker_offline"], "linked broker after the link stops"))
    link, _ = start([*link_cmd, "run", "--state-dir", str(link_state)], "ready:", "link")
    steps.append(run_probe(probe + ["--broker", "remote"], "hub probe after the link restarts"))
    # A link that is up is not a broker that answers: with the broker stopped behind a live
    # link, machine_inspect says so from the broker's side; once it is back on the same state,
    # the same route answers again.
    broker.terminate()
    broker.wait(10)
    steps.append(run_probe(probe + ["--broker", "remote", "--expect-inspect-error", "ipc_io"],
                           "live link, stopped broker"))
    broker, ready = start([*broker_cmd, "--state-dir", str(state), "--config", str(config)], "ready:", "broker restarted")
    steps.append(ready.split("ready:", 1)[1].strip() == endpoint)
    steps.append(run_probe(probe + ["--broker", "remote"], "hub probe after the broker restarts"))
    steps.append(run_cmd([*hub_cmd, "revoke", "--state-dir", hub_state, "--device", "remote"], "hub revoke")[0])
    try:
        exit_code = link.wait(20)
    except subprocess.TimeoutExpired:
        exit_code = None
    print(f"--- revoked link exit {exit_code} (expected 2)", flush=True)
    steps.append(exit_code == 2)
    steps.append(run_probe(probe + ["--broker", "remote", "--expect-error", "device_revoked"], "revoked device refused"))
    link_ok = all(steps)
    print(f"--- link steps: {['ok' if s else 'FAIL' for s in steps]}", flush=True)

    # A machine updates to its hub's build when asked (.ai/machines/archive/spec-machine-update.md, U5).
    if args.update_builds and os.name != "nt":
        build_a, build_b = (str(d.resolve()) for d in args.update_builds)
        update_ok = run_probe([str(HERE / "machine_update_probe.py"), "--installer", "none", "--a", build_a,
                               "--b", build_b, "--work", str(work / "update")], "machine_update from ci-a to ci-b", 600)
    else:
        print("--- machine_update: skipped (needs --update-builds, on Linux)", flush=True)
        update_ok = True

    # Shippin sign-in: a second hub that checks Nomen tokens, against a fake Nomen.
    nomen_ok = run_probe(
        [str(HERE / "nomen_probe.py"), "--devagotchi", str(devagotchi), "--endpoint", endpoint,
         "--git", git, "--cwd", str(workspace), "--work", str(work / "nomen")],
        "Nomen sign-in",
    )
    web_ok = run_probe(
        [str(HERE / "web_probe.py"), "--devagotchi", str(devagotchi), "--endpoint", endpoint,
         "--work", str(work / "web")],
        "browser sign-in",
    )
    # deploy/linux/promote-hub.sh is a bash script for the Linux host it deploys from; Windows
    # cannot run it as a program, so its dry-run is checked on the Linux runners only.
    if os.name != "nt":
        promote_ok = run_probe([str(HERE / "promote_hub_dry_run.py")], "promote-hub dry-run")
    else:
        print("--- promote-hub dry-run: skipped on Windows (a Linux deploy script)", flush=True)
        promote_ok = True
    # The hub keeps everything in Postgres: after every probe above, its state directory
    # holds no SQLite file (the machines' brokers keep theirs; they are not the hub).
    left = sorted(str(p.relative_to(hub_state)) for p in hub_state.rglob("*.sqlite3*"))
    postgres_only = not left
    print(f"--- hub state holds no SQLite: {'ok' if postgres_only else left}", flush=True)
    ok = adapter_ok and hub_ok and board_ok and orgs_ok and analytics_ok and signals_ok and link_ok and update_ok and nomen_ok and web_ok and promote_ok and postgres_only
except SkipRest:
    pass
finally:
    for process in reversed(processes):
        if process.poll() is None:
            process.terminate()
            try:
                process.wait(10)
            except subprocess.TimeoutExpired:
                process.kill()
    if not args.keep:
        time.sleep(0.5)
        shutil.rmtree(work, ignore_errors=True)

print("E2E PASSED" if ok else "E2E FAILED", flush=True)
sys.exit(0 if ok else 1)
