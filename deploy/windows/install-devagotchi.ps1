<#
.SYNOPSIS
  Install Devagotchi on this Windows machine for the current user, start the broker, and
  optionally register `devagotchi mcp` with Claude Desktop and Claude Code.

.DESCRIPTION
  Everything lands under -Root (default $env:DEVAGOTCHI_ROOT, else
  %LOCALAPPDATA%\Devagotchi): versioned binaries, the
  broker config, its private state directory (created by the broker itself) and its log.
  Nothing needs administrator rights. Changes outside -Root happen only with a switch:
    -Autostart              HKCU Run entries so the broker (and the link, if set up) start at logon
    -RegisterClaudeDesktop  adds "devagotchi" to claude_desktop_config.json (backup first)
    -RegisterClaudeCode     runs `claude mcp add --scope user devagotchi ...`
    -Developer              also prints the local MCP command, the Claude Code line and the
                            adapter check (the hub's join script never passes it)
  Re-running moves the version and keeps the config. -Uninstall stops the broker and the
  link and removes the Run entries; files stay for you to delete.

  -ExecPolicy account writes a new broker config whose broker runs commands as this user
  (the `run` tool and `command` lines); without it the broker runs granted executables only.

  With -Hub and -Device, and the one-time code in the DEVAGOTCHI_ENROLL_CODE environment
  variable (as the hub's join script passes it), the machine also joins a Devagotchi hub over
  the link. The code never goes on a command line, where other users of this machine could
  list it; -EnrollCode still works but is deprecated for that reason. The link:
  `devagotchi link` enrolls this machine's own key with the one-time code (from
  `devagotchi hub enroll --device NAME` on the hub host), then holds one outbound connection
  to the hub. No port opens here. Later runs need only -Hub and -Device, or nothing: the
  link keeps its enrollment in <Root>\link-state.

  With -Hub, -Device and -Connect and no code, the machine joins the way the hub's /add line
  does it: `devagotchi link connect` shows a code and the hub's /device page, the machine's
  person approves it there in the browser where they are signed in, and the link enrolls with
  the join code the hub then issues their account. Nothing here needs elevation: -Autostart
  uses the HKCU Run key (a per-user scheduled task can need an administrator under some
  policies; the Run key never does).

  Stopping the broker ends its jobs (Windows default, plan N1: KILL_ON_JOB_CLOSE).

  The one line (free-edition D8), this script as a release asset, with no arguments:
    irm https://github.com/devagotchi/devagotchi/releases/latest/download/install-devagotchi.ps1 | iex
  installs that release for the current user, starts the broker now and at logon (-Autostart),
  and runs `devagotchi setup` for every AI client it finds. The release's copy knows its own
  version ($Release below, set by deploy/scripts/stage-downloads.sh --release), fetches the archive for
  this machine from the same release and checks it against the release's SHA256SUMS.
  DEVAGOTCHI_DOWNLOAD_URL replaces the release's download address (tests).

.EXAMPLE
  .\install-devagotchi.ps1 -Version 0.1.0 -Autostart -RegisterClaudeDesktop
.EXAMPLE
  .\install-devagotchi.ps1 -BinDir .\target\release    # from a local build, in the checkout
.EXAMPLE
  $env:DEVAGOTCHI_ENROLL_CODE = 'dvg-...'; .\install-devagotchi.ps1 -Version 0.1.0 -Autostart -Hub https://hub.example -Device gus
.EXAMPLE
  .\install-devagotchi.ps1 -Version 0.1.0 -Autostart -Hub https://hub.example -Device gus -Connect
#>
[CmdletBinding()]
param(
    [string]$Version = '',
    [string]$ArtifactDir = '',
    [string]$BinDir = '',
    [string]$Root = '',
    [string]$Workspace = '',
    [string]$Repo = 'devagotchi/devagotchi',
    [string]$ClaudeDesktopConfig = (Join-Path $env:APPDATA 'Claude\claude_desktop_config.json'),
    [switch]$Autostart,
    [switch]$RegisterClaudeDesktop,
    [switch]$RegisterClaudeCode,
    [string]$Hub = '',
    [string]$Device = '',
    [string]$EnrollCode = '',
    [switch]$Connect,
    [string]$ExecPolicy = '',
    [switch]$Uninstall,
    [switch]$Developer,
    [switch]$PrintTarget
)

Set-StrictMode -Version 2.0
$ErrorActionPreference = 'Stop'
# Checked here, not by a ValidateSet attribute: `irm ... | iex` runs this text with no
# parameters, and the attribute rejects the empty default before anything runs.
if ($ExecPolicy -and $ExecPolicy -notin @('granted', 'account')) {
    throw "-ExecPolicy is granted or account, not '$ExecPolicy'"
}
# A Windows PowerShell started by a program that PowerShell 7 started (an AI client, a
# terminal's agent, a test harness) inherits 7's module path, where 7's own Utility, Archive
# and CimCmdlets modules come first and do not load here: Get-FileHash, Expand-Archive and
# Get-CimInstance are then not found. Windows PowerShell takes them from its own folder.
if ($PSVersionTable.PSVersion.Major -lt 6) {
    foreach ($module in 'Microsoft.PowerShell.Utility', 'Microsoft.PowerShell.Archive', 'CimCmdlets') {
        Import-Module (Join-Path $PSHOME "Modules\$module")
    }
}
# The release this copy belongs to: empty in the repository; the version on a release's copy.
$Release = ''
# No arguments: the one line, for a person (autostart, and setup at the end).
$OneLine = -not ($Version -or $ArtifactDir -or $BinDir -or $Root -or $Workspace -or $Autostart -or
    $RegisterClaudeDesktop -or $RegisterClaudeCode -or $Hub -or $Device -or $EnrollCode -or $Connect -or
    $ExecPolicy -or $Uninstall -or $Developer -or $PrintTarget)
# The one line's broker runs what its user can, as `devagotchi start`'s and the hub's /add
# line's do (a new config only; an existing broker.json is kept).
if ($OneLine) { $Autostart = [switch]$true; $ExecPolicy = 'account' }
# A release's copy installs its own release unless told otherwise.
if (-not $Version -and -not $BinDir -and $Release) { $Version = $Release }
# Windows PowerShell 5.1 may not offer TLS 1.2 by default; GitHub requires it.
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
if (-not $Root) {
    # No machine- or person-specific default (.ai/machines/patterns/link.md rule 11): the variable,
    # else the user's local app data.
    if ($env:DEVAGOTCHI_ROOT) { $Root = $env:DEVAGOTCHI_ROOT } else { $Root = Join-Path $env:LOCALAPPDATA 'Devagotchi' }
}
if ($EnrollCode) {
    Write-Warning '-EnrollCode puts the code on a command line other users can list; set $env:DEVAGOTCHI_ENROLL_CODE instead. -EnrollCode will be removed.'
}
# The join script hands the code over in the environment, never on a command line.
if (-not $EnrollCode -and $Hub -and $Device -and $env:DEVAGOTCHI_ENROLL_CODE) {
    $EnrollCode = $env:DEVAGOTCHI_ENROLL_CODE
}
# The release build for this machine, from the OS's own architecture: the machine-level
# variable, which x64 emulation on an Arm64 PC and 32-bit (WOW64) PowerShell leave alone,
# unlike the process-level one. Releases exist for x64 and Arm64.
$HostArch = [Environment]::GetEnvironmentVariable('PROCESSOR_ARCHITECTURE', 'Machine')
if (-not $HostArch) { $HostArch = $env:PROCESSOR_ARCHITECTURE }
$Target = switch ($HostArch.ToUpperInvariant()) {
    'AMD64' { 'x86_64-pc-windows-msvc' }
    'ARM64' { 'aarch64-pc-windows-msvc' }
    default { '' }
}
function Assert-Target {
    if (-not $Target) { throw "no Devagotchi release for this machine ($HostArch); releases cover x64 and Arm64. Build it here and use -BinDir" }
}
if ($PrintTarget) { Assert-Target; Write-Output $Target; return }
$RunKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$RunName = 'Devagotchi Broker'
$LinkRunName = 'Devagotchi Link'
$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)

function Step([string]$Message) { Write-Host "`n==> $Message" }

function Write-Utf8([string]$Path, [string]$Text) {
    # Set-Content -Encoding UTF8 writes a BOM on Windows PowerShell 5.1; JSON readers choke on it.
    [System.IO.File]::WriteAllText($Path, $Text, $Utf8NoBom)
}

# One binary plays every role, so a role is told apart by its command line, not its name.
# A broker is `broker run` (this installer, at login) or `start` (started by `devagotchi mcp`
# when none was running).
function Stop-Ours([string]$Role, [string]$Note) {
    $pattern = if ($Role -eq 'broker') { '\s(broker\s+run|start)\b' } else { "\s$Role\s+run\b" }
    $ours = @(Get-CimInstance Win32_Process -Filter "Name = 'devagotchi.exe'" -ErrorAction SilentlyContinue | Where-Object {
        $_.ExecutablePath -and $_.ExecutablePath.StartsWith($Root, [System.StringComparison]::OrdinalIgnoreCase) -and
        $_.CommandLine -and $_.CommandLine -cmatch $pattern
    })
    # The HKCU Run entries start a role through a powershell wrapper that holds its log open
    # for `2>>`, and Start-Ready through `cmd /c ... 2>`; they must be gone too, or the restart
    # below cannot reuse the log.
    $exePath = [regex]::Escape((Join-Path $Root 'current\devagotchi.exe'))
    $wrappers = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object {
        ($_.Name -eq 'powershell.exe' -or $_.Name -eq 'pwsh.exe' -or $_.Name -eq 'cmd.exe') -and $_.ProcessId -ne $PID -and
        $_.CommandLine -and $_.CommandLine -match "(?i)$exePath" -and $_.CommandLine -cmatch $pattern
    })
    foreach ($process in $ours) {
        Write-Host "    stopping devagotchi $Role pid $($process.ProcessId) ($($process.ExecutablePath))$Note"
        $handle = Get-Process -Id $process.ProcessId -ErrorAction SilentlyContinue
        Stop-Process -Id $process.ProcessId -Force -ErrorAction SilentlyContinue
        if ($handle) { $handle.WaitForExit(10000) | Out-Null }
    }
    foreach ($process in $wrappers) {
        Write-Host "    stopping the $($process.Name) wrapper of the $Role, pid $($process.ProcessId)"
        $handle = Get-Process -Id $process.ProcessId -ErrorAction SilentlyContinue
        Stop-Process -Id $process.ProcessId -Force -ErrorAction SilentlyContinue
        if ($handle) { $handle.WaitForExit(10000) | Out-Null }
    }
}
function Stop-OurBroker { Stop-Ours 'broker' '; its jobs end with it' }
function Stop-OurLink { Stop-Ours 'link' '' }

# Runs a native command and echoes its output. Windows PowerShell 5.1 turns a native
# command's stderr into terminating errors under 'Stop' once it is captured, so capture
# under 'Continue' and judge by the exit code instead.
function Invoke-Native([string]$Exe, [string[]]$Arguments) {
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $lines = @(& $Exe @Arguments 2>&1 | ForEach-Object { "$_" })
        $exit = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previous
    }
    foreach ($line in $lines) { Write-Host "    $line" }
    return $exit
}

# Empties $LogPath for a fresh start. Another process may still hold it (a wrapper that
# outlived its child): retry for up to 10 s, then hand back a new log beside it instead.
function Reset-Log([string]$LogPath) {
    if (-not (Test-Path $LogPath)) { return $LogPath }
    for ($i = 0; $i -lt 50; $i++) {
        try { Clear-Content $LogPath -ErrorAction Stop; return $LogPath } catch { Start-Sleep -Milliseconds 200 }
    }
    $fresh = Join-Path (Split-Path -Parent $LogPath) ("{0}-{1}.log" -f [System.IO.Path]::GetFileNameWithoutExtension($LogPath), (Get-Date -Format 'yyyyMMddHHmmss'))
    Write-Host "    $LogPath is still held by another process; logging to $fresh"
    return $fresh
}

# Starts a hidden process with stderr to a fresh log and waits for its ready line. Returns
# the process, the ready line and the log it wrote (normally $LogPath; see Reset-Log).
#
# It starts through the shell (ShellExecute), which hands the new process none of this
# PowerShell's handles. Start-Process with a redirect gave the program the pipes of whoever
# runs this script, so an AI tool running the one line and reading its output waited for ever
# on the broker that held them; clearing the handles' inherit flag first did not stop that.
# cmd /c writes the program's stderr to the log, as the redirect did, and ends when it ends.
function Start-Ready([string]$Exe, [string[]]$Arguments, [string]$WorkDir, [string]$LogPath, [string]$Pattern, [string]$What) {
    $LogPath = Reset-Log $LogPath
    $info = New-Object System.Diagnostics.ProcessStartInfo
    $info.FileName = Join-Path $env:SystemRoot 'System32\cmd.exe'
    $info.Arguments = '/d /s /c " "' + $Exe + '" ' + ($Arguments -join ' ') + ' 2> "' + $LogPath + '" "'
    $info.WorkingDirectory = $WorkDir
    $info.UseShellExecute = $true
    $info.WindowStyle = [System.Diagnostics.ProcessWindowStyle]::Hidden
    $shell = [System.Diagnostics.Process]::Start($info)
    for ($i = 0; $i -lt 150; $i++) {
        Start-Sleep -Milliseconds 100
        if ($shell.HasExited) { break }
        if (Test-Path $LogPath) {
            $line = Get-Content $LogPath -ErrorAction SilentlyContinue | Where-Object { $_ -match $Pattern } | Select-Object -First 1
            if ($line) {
                # The program itself (cmd's child of its name, not its console host), for its
                # pid; cmd if it cannot be found.
                $name = Split-Path -Leaf $Exe
                $program = Get-CimInstance Win32_Process -Filter "ParentProcessId = $($shell.Id) AND Name = '$name'" -ErrorAction SilentlyContinue |
                    Select-Object -First 1
                $process = if ($program) { Get-Process -Id $program.ProcessId -ErrorAction SilentlyContinue }
                if (-not $process) { $process = $shell }
                return @{ Process = $process; Line = $line; Log = $LogPath }
            }
        }
    }
    Get-Content $LogPath -ErrorAction SilentlyContinue | Write-Host
    if ($shell.HasExited) {
        $status = "exited with $($shell.ExitCode)"
    } else {
        $status = 'still running, no ready line'
        Get-CimInstance Win32_Process -Filter "ParentProcessId = $($shell.Id)" -ErrorAction SilentlyContinue |
            ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
        Stop-Process -Id $shell.Id -Force -ErrorAction SilentlyContinue
    }
    throw "$What did not report ready ($status); see $LogPath"
}

$Bin = Join-Path $Root 'current'
$ConfigDir = Join-Path $Root 'config'
$Config = Join-Path $ConfigDir 'broker.json'
$State = Join-Path $Root 'state'
$Logs = Join-Path $Root 'logs'
$Log = Join-Path $Logs 'broker.log'
$EndpointFile = Join-Path $Root 'endpoint.txt'
$LinkState = Join-Path $Root 'link-state'
$LinkLog = Join-Path $Logs 'link.log'

if ($Uninstall) {
    Step 'Uninstall'
    Stop-OurLink
    Stop-OurBroker
    foreach ($name in $RunName, $LinkRunName) {
        if (Get-ItemProperty -Path $RunKey -Name $name -ErrorAction SilentlyContinue) {
            Remove-ItemProperty -Path $RunKey -Name $name
            Write-Host "    removed $RunKey\$name"
        }
    }
    foreach ($name in 'DEVAGOTCHI_STATE_DIR', 'DEVAGOTCHI_BROKER_CONFIG', 'DEVAGOTCHI_CONFIG_DIR') {
        $value = [Environment]::GetEnvironmentVariable($name, 'User')
        if ($value -and $value.StartsWith($Root, [System.StringComparison]::OrdinalIgnoreCase)) {
            [Environment]::SetEnvironmentVariable($name, $null, 'User')
            Write-Host "    removed the user variable $name"
        }
    }
    Write-Host "    left in place: $Root (binaries, config, journal). Delete it yourself when you no longer need the history."
    Write-Host "    left in place: any 'devagotchi' entry in $ClaudeDesktopConfig and in Claude Code (claude mcp remove devagotchi)."
    return
}

# ---------------------------------------------------------------- binaries
New-Item -ItemType Directory -Force -Path $Root, $ConfigDir, $Logs | Out-Null
$exes = @('devagotchi.exe')

if ($BinDir) {
    Step "Binaries from build directory $BinDir"
    if (-not $Version) {
        # A new folder every time: a reinstall within the same second must never copy over
        # the binaries the running broker and link were started from (Windows locks them).
        $stamp = 'local-' + (Get-Date -Format 'yyyyMMddHHmmssfff')
        $Version = $stamp
        $n = 1
        while (Test-Path (Join-Path $Root "versions\$Version")) { $Version = "$stamp-$n"; $n++ }
    }
    $dest = Join-Path $Root "versions\$Version"
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    foreach ($exe in $exes) {
        $source = Join-Path $BinDir $exe
        if (-not (Test-Path $source)) { throw "missing $source (cargo build --locked --bins)" }
        Copy-Item -Force $source $dest
    }
} else {
    Assert-Target
    if (-not $Version) {
        Step "Resolving the latest release of $Repo"
        $latest = Invoke-RestMethod -UseBasicParsing "https://api.github.com/repos/$Repo/releases/latest"
        $Version = $latest.tag_name -replace '^v', ''
    }
    Step "Devagotchi $Version for $Target"
    $dest = Join-Path $Root "versions\$Version"
    $download = Join-Path $Root "downloads\$Version"
    New-Item -ItemType Directory -Force -Path $dest, $download | Out-Null
    # The release: its archives and SHA256SUMS, which lists every archive and both installers
    # (deploy/scripts/stage-downloads.sh --release). -ArtifactDir: an archive and its .sha256, as the
    # hub's join script and the link's update hand them over.
    $base = if ($env:DEVAGOTCHI_DOWNLOAD_URL) { $env:DEVAGOTCHI_DOWNLOAD_URL.TrimEnd('/') } else { "https://github.com/$Repo/releases/download/v$Version" }
    foreach ($app in @('devagotchi')) {
        $zip = "$app-$Target.zip"
        if ($ArtifactDir) {
            foreach ($name in $zip, "$zip.sha256") { Copy-Item -Force (Join-Path $ArtifactDir $name) (Join-Path $download $name) }
            $expected = ((Get-Content -Raw (Join-Path $download "$zip.sha256")).Trim() -split '\s+')[0].ToLowerInvariant()
        } else {
            # No progress bar: Windows PowerShell 5.1 downloads many times slower with one.
            $ProgressPreference = 'SilentlyContinue'
            foreach ($name in 'SHA256SUMS', $zip) {
                try { Invoke-WebRequest -UseBasicParsing "$base/$name" -OutFile (Join-Path $download $name) }
                catch { throw "could not download $name from ${base}: $($_.Exception.Message)" }
            }
            $line = @(Get-Content (Join-Path $download 'SHA256SUMS') | Where-Object { ($_ -split '\s+')[-1].TrimStart('*') -eq $zip })
            if ($line.Count -ne 1) { throw "SHA256SUMS at $base lists no $zip" }
            $expected = ($line[0].Trim() -split '\s+')[0].ToLowerInvariant()
        }
        $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $download $zip)).Hash.ToLowerInvariant()
        if ($expected -ne $actual) { throw "checksum mismatch for ${zip}: expected $expected, got $actual" }
        Write-Host "    sha256 ok: $zip"
        if (-not $ArtifactDir -and (Get-Command gh -ErrorAction SilentlyContinue)) {
            # Best effort, as in install-devagotchi.sh: a gh that is not signed in says so on
            # stderr, which Windows PowerShell 5.1 turns into a terminating error under 'Stop'.
            $ErrorActionPreference = 'Continue'
            & gh attestation verify (Join-Path $download $zip) --repo $Repo *> $null
            $verified = $LASTEXITCODE -eq 0
            $ErrorActionPreference = 'Stop'
            if ($verified) { Write-Host "    provenance verified: $zip" } else { Write-Host "    (provenance not verified for $zip)" }
        }
        $unpack = Join-Path $download $app
        Expand-Archive -Force -Path (Join-Path $download $zip) -DestinationPath $unpack
        # Running the same version again (the one line, run twice): Windows cannot replace a
        # program that runs, so ours stop before its copy is replaced.
        Stop-OurLink
        Stop-OurBroker
        Get-ChildItem -Recurse -File -Path $unpack -Include $exes | ForEach-Object { Copy-Item -Force $_.FullName $dest }
    }
}
foreach ($exe in $exes) {
    if (-not (Test-Path (Join-Path $dest $exe))) { throw "$exe missing from $dest" }
}

Stop-OurLink
Stop-OurBroker
if (Test-Path $Bin) {
    # `current` is a junction; removing it never touches the version it points at.
    (Get-Item $Bin).Delete()
}
New-Item -ItemType Junction -Path $Bin -Target $dest | Out-Null
Write-Host "    $Bin -> $dest"

# ---------------------------------------------------------------- config
Step 'Broker config (grants = the toolchains present on this machine)'
if (-not $Workspace -and (Test-Path $Config)) {
    # An installed machine keeps the workspace its config already names: an update passes no
    # -Workspace, and must not move it.
    $saved = Get-Content -Raw $Config | ConvertFrom-Json
    if ($saved.PSObject.Properties['workspace']) { $Workspace = $saved.workspace }
}
if (-not $Workspace) { $Workspace = Join-Path $Root 'workspace' }
New-Item -ItemType Directory -Force -Path $Workspace | Out-Null
$Workspace = (Resolve-Path $Workspace).ProviderPath
if (-not (Test-Path $Config)) {
    $grants = New-Object System.Collections.Generic.List[string]
    foreach ($name in 'git', 'rg', 'node', 'python', 'pwsh', 'cargo', 'rustup', 'go', 'uv') {
        $command = Get-Command $name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if (-not $command) { continue }
        $path = $command.Source
        # App execution aliases (WindowsApps) are reparse points the broker will not run.
        if ($path -like '*\WindowsApps\*') { continue }
        if ($path -notmatch '\.(exe|com)$') { continue }
        $path = (Get-Item $path).FullName
        if (-not $grants.Contains($path)) { $grants.Add($path) }
    }
    $broker = [ordered]@{
        workspace           = $Workspace
        allowed_executables = $grants.ToArray()
        output_limit_bytes  = 262144
        max_operations      = 64
        max_concurrent      = 4
    }
    if ($ExecPolicy) { $broker['exec_policy'] = $ExecPolicy }
    Write-Utf8 $Config ($broker | ConvertTo-Json -Depth 4)
    Write-Host "    wrote $Config with $($grants.Count) grants; workspace $Workspace$(if ($ExecPolicy) { "; exec_policy $ExecPolicy" })"
} else {
    Write-Host "    kept existing $Config"
}

# ---------------------------------------------------------------- start
Step 'Starting the broker'
$brokerExe = Join-Path $Bin 'devagotchi.exe'
$ready = Start-Ready $brokerExe @('broker', 'run', '--state-dir', "`"$State`"", '--config', "`"$Config`"") $Workspace $Log 'devagotchi broker ready: (.+)$' 'the broker'
$endpoint = ($ready.Line -replace '^.*devagotchi broker ready: ', '').Trim()
Write-Utf8 $EndpointFile $endpoint
# The log this run wrote; the Run entry still appends to $Log.
$brokerLog = $ready.Log
Write-Host "    ready: $endpoint (pid $($ready.Process.Id)); log $brokerLog"
# `devagotchi mcp` and `devagotchi setup` find this broker through these, in every new shell
# and AI client, instead of starting a second one under %LOCALAPPDATA% on C:. Only the
# broker's config file is named: the sign-in (`devagotchi login`) stays in %APPDATA%.
foreach ($pair in @(@('DEVAGOTCHI_STATE_DIR', $State), @('DEVAGOTCHI_BROKER_CONFIG', $Config))) {
    [Environment]::SetEnvironmentVariable($pair[0], $pair[1], 'User')
    Set-Item -Path "Env:$($pair[0])" -Value $pair[1]
}
# An earlier build of this installer moved the whole config directory, sign-in included.
$old = [Environment]::GetEnvironmentVariable('DEVAGOTCHI_CONFIG_DIR', 'User')
if ($old -and $old.StartsWith($Root, [System.StringComparison]::OrdinalIgnoreCase)) {
    [Environment]::SetEnvironmentVariable('DEVAGOTCHI_CONFIG_DIR', $null, 'User')
    Remove-Item Env:DEVAGOTCHI_CONFIG_DIR -ErrorAction SilentlyContinue
    Write-Host "    removed the user variable DEVAGOTCHI_CONFIG_DIR an earlier install set"
}
Write-Host "    user variables DEVAGOTCHI_STATE_DIR=$State and DEVAGOTCHI_BROKER_CONFIG=$Config"

# ---------------------------------------------------------------- link
$linkExe = Join-Path $Bin 'devagotchi.exe'
$linked = $false
if ($EnrollCode) {
    if (-not $Hub -or -not $Device) { throw '-EnrollCode needs -Hub and -Device' }
    Step "Enrolling this machine as '$Device' on $Hub"
    # The code is spent here. It reaches the link through this process's environment for
    # one call, never a command line other users can list, a file, a log or the Run entry.
    $env:DEVAGOTCHI_ENROLL_CODE = $EnrollCode
    try {
        $exit = Invoke-Native $linkExe @('link', 'enroll', '--state-dir', $LinkState, '--hub', $Hub, '--device', $Device, '--broker', $endpoint)
    } finally {
        Remove-Item Env:DEVAGOTCHI_ENROLL_CODE -ErrorAction SilentlyContinue
    }
    if ($exit -ne 0) { throw "devagotchi link enroll failed ($exit); ask the hub operator for a fresh code" }
} elseif ($Connect) {
    if (-not $Hub -or -not $Device) { throw '-Connect needs -Hub and -Device' }
    Step "Adding this machine to $Hub as '$Device'"
    # The machine shows a code and waits for its person to approve it on the hub; its output
    # goes straight to this console (not captured) so the code shows while it waits. An
    # already joined machine asks nothing.
    & $linkExe link connect --state-dir $LinkState --hub $Hub --device $Device --broker $endpoint
    if ($LASTEXITCODE -ne 0) { throw "this machine did not join $Hub (exit $LASTEXITCODE, the reason is above); run the same line again for a new code" }
}
if (Test-Path (Join-Path $LinkState 'link.json')) {
    Step 'Starting the link'
    $ready = Start-Ready $linkExe @('link', 'run', '--state-dir', "`"$LinkState`"") $Root $LinkLog 'devagotchi link ready:' 'the link'
    $linkLogUsed = $ready.Log
    Write-Host "    $($ready.Line.Trim()) (pid $($ready.Process.Id)); log $linkLogUsed"
    $linked = $true
} elseif ($Hub -or $Device) {
    throw 'this machine has not joined yet: pass -Connect, or set $env:DEVAGOTCHI_ENROLL_CODE to the code from the hub, with -Hub and -Device once'
}

# ---------------------------------------------------------------- autostart
if ($Autostart) {
    Step 'Autostart at logon (HKCU Run)'
    $command = "powershell.exe -NoProfile -NonInteractive -WindowStyle Hidden -Command `"& '$brokerExe' broker run --state-dir '$State' --config '$Config' 2>> '$Log'`""
    New-Item -Path $RunKey -Force | Out-Null
    Set-ItemProperty -Path $RunKey -Name $RunName -Value $command
    Write-Host "    $RunKey\$RunName set"
    if ($linked) {
        # The link reconnects on its own, so it may start before the broker is listening.
        $linkCommand = "powershell.exe -NoProfile -NonInteractive -WindowStyle Hidden -Command `"& '$linkExe' link run --state-dir '$LinkState' 2>> '$LinkLog'`""
        Set-ItemProperty -Path $RunKey -Name $LinkRunName -Value $linkCommand
        Write-Host "    $RunKey\$LinkRunName set"
    }
}

# ---------------------------------------------------------------- MCP hosts
$mcpExe = Join-Path $Bin 'devagotchi.exe'
if ($RegisterClaudeDesktop) {
    Step "Claude Desktop: $ClaudeDesktopConfig"
    $dir = Split-Path -Parent $ClaudeDesktopConfig
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    if (Test-Path $ClaudeDesktopConfig) {
        $backup = "$ClaudeDesktopConfig.bak-$(Get-Date -Format 'yyyyMMddHHmmss')"
        Copy-Item $ClaudeDesktopConfig $backup
        Write-Host "    backup $backup"
        $raw = Get-Content -Raw $ClaudeDesktopConfig
        if ($raw.Trim()) { $desktop = $raw | ConvertFrom-Json } else { $desktop = New-Object PSObject }
    } else {
        $desktop = New-Object PSObject
    }
    if (-not ($desktop.PSObject.Properties.Name -contains 'mcpServers')) {
        $desktop | Add-Member -NotePropertyName mcpServers -NotePropertyValue (New-Object PSObject)
    }
    $entry = [ordered]@{ command = $mcpExe; args = @('mcp', '--socket', $endpoint) }
    if ($desktop.mcpServers.PSObject.Properties.Name -contains 'devagotchi') {
        $desktop.mcpServers.devagotchi = $entry
    } else {
        $desktop.mcpServers | Add-Member -NotePropertyName devagotchi -NotePropertyValue $entry
    }
    Write-Utf8 $ClaudeDesktopConfig ($desktop | ConvertTo-Json -Depth 20)
    Write-Host "    'devagotchi' registered; restart Claude Desktop to load it"
}
if ($RegisterClaudeCode) {
    Step 'Claude Code'
    if (Get-Command claude -ErrorAction SilentlyContinue) {
        & claude mcp remove --scope user devagotchi *> $null
        & claude mcp add --scope user devagotchi -- $mcpExe mcp --socket $endpoint
        if ($LASTEXITCODE -ne 0) { throw 'claude mcp add failed' }
    } else {
        Write-Host '    claude is not on PATH; skipped'
    }
}

# ---------------------------------------------------------------- AI clients
# The one line ends with `devagotchi setup`: every AI client found here gets the MCP server
# `devagotchi`. Not finding one is said, not fatal: the machine is installed.
if ($OneLine) {
    Step 'Your AI clients (devagotchi setup)'
    & $mcpExe setup
    if ($LASTEXITCODE -ne 0) { Write-Host "    setup did not finish (above); once your AI client is installed, run: & `"$mcpExe`" setup" }
}

Step 'Done'
if ($linked) { Write-Host "    Link:        this machine answers the hub as its broker; log $linkLogUsed" }
Write-Host "    Log: $brokerLog"
if ($Developer) {
    Write-Host "    MCP command: `"$mcpExe`" mcp --socket $endpoint"
    Write-Host "    Claude Code: claude mcp add --scope user devagotchi -- `"$mcpExe`" mcp --socket $endpoint"
    Write-Host "    Check:       python tests\adapter_probe.py $endpoint --adapter `"$mcpExe`" mcp --git <path to git.exe> --cwd `"$Workspace`""
}
