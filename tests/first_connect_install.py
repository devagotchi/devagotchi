"""The install and the machine of the solo journey (tests/first_connect.py).

This build, staged twice from one archive for this machine:

- as a release, the way `deploy/scripts/stage-downloads.sh --release` lays one out: the archive, the
  three installers stamped with the release's version, `SHA256SUMS` over all of them and
  `VERSION`. It is served on 127.0.0.1 (`install_check.serve`), and the README's own install
  line for this system runs against it with the release address replaced and
  `DEVAGOTCHI_DOWNLOAD_URL` pointing there, as `tests/install_check.py` runs it;
- as a hub's downloads (the same layout, the installers unstamped, as `stage-downloads.sh`
  without `--release` makes them), which the hub's code-free `/add` line installs from.

Everything installs into a throwaway home: HOME (and on Windows USERPROFILE, LOCALAPPDATA and
APPDATA) point into the run's own directory, nothing names another config directory, and on
Linux no systemd user manager is reachable, so the broker and the link run in the background
from that home (the installer's own fallback) instead of as the real user's units. What still
reaches outside it: on Windows the installer's HKCU Run entries and user variables, on macOS its
LaunchAgents in the user's GUI session. `uninstall` takes them back; `allowed` says where the
install runs at all.
"""
import hashlib
import io
import os
import re
import shutil
import subprocess
import sys
import tarfile
import threading
import zipfile
from pathlib import Path

from install_check import RELEASE, hosted, readme_line, serve, stub_claude, this_triple

ROOT = Path(__file__).resolve().parent.parent
WINDOWS = os.name == "nt"
MACOS = sys.platform == "darwin"
# The version this run's release and hub hand out: a plain version, as stage-downloads.sh checks.
VERSION = "journey-1"
INSTALLERS = {
    "install-devagotchi.sh": ROOT / "deploy/linux/install-devagotchi.sh",
    "install-devagotchi-macos.sh": ROOT / "deploy/macos/install-devagotchi.sh",
    "install-devagotchi.ps1": ROOT / "deploy/windows/install-devagotchi.ps1",
}
# What --release stamps (stage-downloads.sh's two sed lines), and with what.
STAMPS = {
    "install-devagotchi.sh": (rb"^RELEASE=''(?=\r?$)", b"RELEASE='%s'"),
    "install-devagotchi-macos.sh": (rb"^RELEASE=''(?=\r?$)", b"RELEASE='%s'"),
    "install-devagotchi.ps1": (rb"^\$Release = ''", b"$Release = '%s'"),
}


def allowed() -> str | None:
    """Why the install may not run here, or None. On a GitHub-hosted runner it always may; on
    Linux the throwaway home holds all of it; elsewhere it would change this user's Run key or
    LaunchAgents, which a developer's machine keeps."""
    if hosted() or (not WINDOWS and not MACOS):
        return None
    return ("the install changes this user's HKCU Run entries and user variables (Windows) or "
            "LaunchAgents (macOS): it runs on a GitHub-hosted runner, or on Linux")


def archive(binary: Path, triple: str) -> tuple[str, bytes]:
    """This machine's release archive of `binary`: a zip on Windows, a tar.xz elsewhere, the
    program at its root (each installer finds it by name)."""
    packed = io.BytesIO()
    if triple.endswith("-windows-msvc"):
        with zipfile.ZipFile(packed, "w", zipfile.ZIP_DEFLATED) as zipped:
            zipped.write(binary, "devagotchi.exe")
        return f"devagotchi-{triple}.zip", packed.getvalue()
    with tarfile.open(fileobj=packed, mode="w:xz", preset=0) as tarred:
        info = tarred.gettarinfo(str(binary), arcname="devagotchi")
        info.mode = 0o755
        with open(binary, "rb") as program:
            tarred.addfile(info, program)
    return f"devagotchi-{triple}.tar.xz", packed.getvalue()


def stage(work: Path, binary: Path) -> tuple[str, Path, Path]:
    """(this machine's target, the release's files, the hub's downloads)."""
    triple = this_triple()
    name, packed = archive(binary, triple)
    made = []
    for kind in ("release", "hub"):
        out = work / f"{kind}-files"
        out.mkdir()
        (out / name).write_bytes(packed)
        for file, source in INSTALLERS.items():
            text = source.read_bytes()
            if kind == "release":
                pattern, line = STAMPS[file]
                text, stamped = re.subn(pattern, line % VERSION.encode(), text, count=1, flags=re.M)
                assert stamped == 1, f"{source} has no line to stamp with the release's version"
            (out / file).write_bytes(text)
        sums = "".join(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n"
                       for path in sorted(out.iterdir()))
        (out / "SHA256SUMS").write_text(sums, encoding="utf-8", newline="\n")
        (out / "VERSION").write_text(VERSION + "\n", encoding="utf-8", newline="\n")
        made.append(out)
    return triple, made[0], made[1]


def home_env(work: Path) -> dict:
    """The environment of a person whose home is `work/home`, with Claude Desktop's folder and
    `~/.codex` there and a `claude` that only records what it is asked, so `devagotchi setup`
    finds three clients and runs its own check."""
    home = work / "home"
    home.mkdir()
    dropped = ("CODEX_HOME", "ZDOTDIR", "DBUS_SESSION_BUS_ADDRESS", "PSMODULEPATH")
    env = {k: v for k, v in os.environ.items()
           if not k.upper().startswith(("DEVAGOTCHI_", "XDG_")) and k.upper() not in dropped}
    env["HOME"] = str(home)
    # Every process the journey starts logs at debug (JSON lines in each state's logs/), which
    # the journey prints when it fails.
    env["DEVAGOTCHI_LOG"] = "debug"
    if WINDOWS:
        local, roaming = home / "AppData" / "Local", home / "AppData" / "Roaming"
        local.mkdir(parents=True)
        env.update(USERPROFILE=str(home), LOCALAPPDATA=str(local), APPDATA=str(roaming))
        desktop = roaming
    elif MACOS:
        desktop = home / "Library" / "Application Support"
    else:
        desktop = home / ".config"
    (desktop / "Claude").mkdir(parents=True)
    (home / ".codex").mkdir()
    stubs = work / "stubs"
    stubs.mkdir()
    stub_claude(stubs, work / "claude-calls.txt")
    env["PATH"] = str(stubs) + os.pathsep + env.get("PATH", "")
    return env


def installer_env(env: dict) -> dict:
    """`env` for our installer: on Windows, with this process's own module path. On a runner
    that is PowerShell 7's (the step's shell), as an AI client started from PowerShell 7 hands
    it to the Windows PowerShell that runs the one line; 7's modules then come before Windows
    PowerShell's own, and the installer must still find Get-FileHash, Expand-Archive and
    Get-CimInstance. The journey's other processes keep `home_env`'s, which has none."""
    path = os.environ.get("PSModulePath")
    return {**env, "PSModulePath": path} if WINDOWS and path else env


def installed(env: dict) -> Path:
    """Where the installer puts the program for the person whose environment `env` is."""
    if WINDOWS:
        return Path(env["LOCALAPPDATA"]) / "Devagotchi" / "current" / "devagotchi.exe"
    return Path(env["HOME"]) / ".local" / "bin" / "devagotchi"


def shell(line: str, work: Path, name: str) -> list[str]:
    """How a person runs `line`: `sh -c` (dash on Ubuntu, as `curl … | sh` reads it), or
    Windows PowerShell for `irm … | iex`."""
    if not WINDOWS:
        return ["sh", "-c", line]
    script = work / f"{name}.ps1"
    script.write_text(line + "\r\nexit $LASTEXITCODE\r\n", encoding="utf-8")
    return ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(script)]


def install(release: Path, env: dict, work: Path):
    """The README's line for this system, run against `release` served on 127.0.0.1: (the line
    as run, its finished process, the paths it fetched)."""
    base, asked = serve(release)
    published = readme_line(ROOT / "README.md",
                            "install-devagotchi.ps1" if WINDOWS else "install-devagotchi.sh")
    line = published.replace(RELEASE, base)
    # Read as an AI tool reads a command it ran: its output through pipes, until they close.
    # A process the line leaves running must not hold them, or that tool waits for ever; so
    # the line's own end is waited for, then its pipes for a short while, and a pipe still open
    # is reported (`held`) instead of hanging this journey.
    argv = shell(line, work, "install-line")
    process = subprocess.Popen(argv, env={**installer_env(env),
                                          "DEVAGOTCHI_DOWNLOAD_URL": base.rstrip("/")},
                               stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, encoding="utf-8", errors="replace")
    said = {"stdout": [], "stderr": []}
    readers = [threading.Thread(target=lambda name, stream: said[name].append(stream.read()),
                                args=(name, getattr(process, name)), daemon=True)
               for name in ("stdout", "stderr")]
    for reader in readers:
        reader.start()
    try:
        process.wait(timeout=600)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()
    for reader in readers:
        reader.join(timeout=30)
    held = any(reader.is_alive() for reader in readers)
    done = subprocess.CompletedProcess(argv, process.returncode, "".join(said["stdout"]),
                                       "".join(said["stderr"]))
    return line, done, list(asked), held


class Running:
    """A line that runs on: every line it prints kept, read on a thread (Windows pipes too)."""

    def __init__(self, argv: list[str], env: dict):
        self.process = subprocess.Popen(argv, env=env, stdin=subprocess.DEVNULL,
                                        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                        encoding="utf-8", errors="replace")
        self.said: list[str] = []
        self.changed = threading.Condition()
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        for line in self.process.stdout:
            with self.changed:
                self.said.append(line)
                self.changed.notify_all()
        with self.changed:
            self.changed.notify_all()

    def first(self, pattern: re.Pattern, timeout: float) -> str | None:
        """The first match of `pattern` in what it printed, waiting up to `timeout` seconds."""
        with self.changed:
            found = self.changed.wait_for(
                lambda: pattern.search("".join(self.said)) or self.process.poll() is not None,
                timeout)
            match = pattern.search("".join(self.said))
        return match.group(1) if found and match else None

    def text(self) -> str:
        with self.changed:
            return "".join(self.said)


def uninstall(env: dict, work: Path) -> None:
    """The installer's own uninstall for that person, then any process of the run's that is
    left (its programs all live under `work`)."""
    if WINDOWS:
        argv = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
                str(INSTALLERS["install-devagotchi.ps1"]), "-Uninstall"]
    elif MACOS:
        argv = ["sh", str(INSTALLERS["install-devagotchi-macos.sh"]), "--uninstall"]
    else:
        argv = ["bash", str(INSTALLERS["install-devagotchi.sh"]), "--uninstall", "--scope", "user"]
    done = subprocess.run(argv, env=installer_env(env), stdin=subprocess.DEVNULL,
                          capture_output=True, encoding="utf-8", errors="replace", timeout=300)
    print(f"--- uninstall: exit {done.returncode}", done.stdout[-2000:], done.stderr[-2000:],
          sep="\n", flush=True)
    if WINDOWS:
        under = str(work).replace("'", "''")
        sweep = ("Get-CimInstance Win32_Process -Filter \"Name = 'devagotchi.exe'\" | "
                 f"Where-Object {{ $_.ExecutablePath -and $_.ExecutablePath.StartsWith('{under}', "
                 "[StringComparison]::OrdinalIgnoreCase) } | "
                 "ForEach-Object { Stop-Process -Id $_.ProcessId -Force }")
        subprocess.run(["powershell", "-NoProfile", "-Command", sweep], env=env,
                       capture_output=True, timeout=120)
    elif shutil.which("pkill"):
        subprocess.run(["pkill", "-KILL", "-f", "--", re.escape(str(work))], capture_output=True)
