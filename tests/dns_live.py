#!/usr/bin/env python3
"""Each DNS adapter proven against its vendor's real service, with the operator's own credentials.

For each `--provider` named, this runs `devagotchi hub dns prove PROVIDER --domain DOMAIN --stdin
--json` (apps/hub/src/deployment/dns/zone/proof): in DOMAIN's zone at that provider it creates one TXT
record under a test label (`_dns-proof` unless `--label` says), reads it back, changes it, reads
that back, deletes it and finds nothing left, and says each step. Then it prints one line per
provider and step, and with `--record` writes each run into the adapter's record
(`apps/hub/src/deployment/dns/zone/<provider>/proof.json`), which is what releases the adapter on every
build: a provider with a passing run there no longer waits behind the `dns.untried_adapters`
release flag. Commit the records it changed.

The operator runs it, on their own terminal, never an AI and never CI. The credentials are read
for each provider in its catalog entry's order (`services/ops/providers/catalog/dns/<provider>.json`
`credentials`): from the environment variable `DNS_LIVE_<PROVIDER>_<CREDENTIAL>` when it is set
(`DNS_LIVE_PORKBUN_API_KEY`; `-` in an id is `_`), else asked here, a secret one without echo. They
go to the command on its stdin, never on a command line, and are kept nowhere. The record keeps
the day, the build and each step's outcome: no domain, no account, no credential.

    python tests/dns_live.py --domain example.com --provider porkbun --provider cloudflare
    python tests/dns_live.py --domain example.com --provider porkbun --record

`--binary` names the devagotchi binary (default: `devagotchi` on PATH; a checkout's
`target/debug/devagotchi` after `cargo build -p devagotchi`). Exit status 1 when a provider did
not pass every step, 2 when one could not be run.
"""

import argparse
import getpass
import json
import os
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CATALOG = ROOT / "services" / "ops" / "providers" / "catalog" / "dns"
ZONES = ROOT / "apps" / "hub" / "src" / "deployment" / "dns" / "zone"
STEPS = ["zone", "create", "read", "change", "delete"]


def entry(provider):
    path = CATALOG / f"{provider}.json"
    if not path.is_file():
        known = sorted(p.stem for p in CATALOG.glob("*.json"))
        raise SystemExit(f"no DNS catalog entry {provider!r}; the entries: {', '.join(known)}")
    return json.loads(path.read_text(encoding="utf-8"))


def credentials(provider, spec):
    """Each credential in the entry's order: from its variable, or asked here."""
    lines = []
    for credential in spec["credentials"]:
        variable = f"DNS_LIVE_{provider}_{credential['id']}".upper().replace("-", "_")
        value = os.environ.get(variable)
        if value is None:
            label = f"{spec['name']} {credential['label']}"
            if credential.get("optional"):
                label += " (optional, Enter to leave it out)"
            ask = getpass.getpass if credential.get("secret") else input
            value = ask(f"{label} [{variable}]: ")
        if "\n" in value or "\r" in value:
            # A key file (a service account's JSON) is one line on stdin.
            value = json.dumps(json.loads(value), separators=(",", ":"))
        lines.append(value)
    return "\n".join(lines) + "\n"


def prove(binary, provider, domain, label, stdin):
    command = [binary, "hub", "dns", "prove", provider, "--domain", domain, "--stdin", "--json"]
    if label:
        command += ["--label", label]
    done = subprocess.run(command, input=stdin, capture_output=True, text=True, timeout=300)
    last = [line for line in done.stdout.splitlines() if line.startswith("{")]
    if not last:
        return None, (done.stderr or done.stdout).strip()
    said = json.loads(last[-1])
    return (said["run"], said["record"]), done.stderr.strip()


def record(provider, kept):
    """The run as the command records it (no words: they name the domain), kept in the
    adapter's proof.json."""
    path = ZONES / provider.replace("-", "_") / "proof.json"
    proof = json.loads(path.read_text(encoding="utf-8"))
    proof.setdefault("runs", []).append(kept)
    with open(path, "w", encoding="utf-8", newline="\n") as out:
        out.write(json.dumps(proof, indent=2) + "\n")
    return path


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--domain", required=True, help="a domain whose zone the provider holds")
    parser.add_argument("--provider", action="append", required=True, help="a DNS catalog entry's id; repeat for more")
    parser.add_argument("--label", help="the label the TXT record goes under (default _dns-proof)")
    parser.add_argument("--binary", default="devagotchi", help="the devagotchi binary")
    parser.add_argument("--record", action="store_true", help="write each run into the adapter's proof.json")
    args = parser.parse_args()
    binary = shutil.which(args.binary) or args.binary
    if not pathlib.Path(binary).exists():
        raise SystemExit(f"{args.binary} is not found: build it (cargo build -p devagotchi) and name it with --binary")

    results = []
    for provider in args.provider:
        spec = entry(provider)
        ran, said = prove(binary, provider, args.domain, args.label, credentials(provider, spec))
        results.append((provider, spec["name"], ran, said))

    failed = unrun = 0
    for provider, name, ran, said in results:
        if ran is None:
            unrun += 1
            print(f"{provider:<18} NOT RUN  {said}")
            continue
        run, kept = ran
        verdict = "passed" if run["passed"] else "FAILED"
        failed += 0 if run["passed"] else 1
        print(f"{provider:<18} {verdict}  ({name}, build {run['build']}, {run['on']})")
        for step in run["steps"]:
            print(f"    {step['step']:<7} {step['outcome']:<8} {step.get('words', '')}")
        if args.record:
            print(f"    recorded in {record(provider, kept).relative_to(ROOT)}")
    print(f"{len(results) - failed - unrun} passed, {failed} failed, {unrun} not run")
    if unrun:
        sys.exit(2)
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
