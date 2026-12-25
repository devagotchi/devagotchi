# devagotchi: add this Windows PC to @HUB@, for the person who approves it.
# No administrator: it installs for the user who runs it (under their local app data), starts
# at their logon (the HKCU Run key, which needs no elevation), and joins once its person
# approves the code it shows, on @HUB@/device in the browser where they are signed in. Every
# download is checked against the checksum written here by the hub.
# Run in PowerShell: irm <this URL> | iex
& {
    $ErrorActionPreference = 'Stop'
    $hub = '@HUB@'
    $name = '@NAME@'
    $version = '@VERSION@'
    if (-not $name) {
        # No name in the line: this PC's name, as a machine name (a-z, 0-9, dashes).
        $name = ($env:COMPUTERNAME.ToLowerInvariant() -replace '[^a-z0-9-]', '-').Trim('-')
        if ($name.Length -gt 40) { $name = $name.Substring(0, 40).TrimEnd('-') }
        if (-not $name) { $name = 'windows' }
    }
    $arch = [Environment]::GetEnvironmentVariable('PROCESSOR_ARCHITECTURE', 'Machine')
    if (-not $arch) { $arch = $env:PROCESSOR_ARCHITECTURE }
    switch ($arch.ToUpperInvariant()) {
        'AMD64' { $target = 'x86_64-pc-windows-msvc'; $sum = '@SHA_WINDOWS_X86_64@' }
        'ARM64' { $target = 'aarch64-pc-windows-msvc'; $sum = '@SHA_WINDOWS_AARCH64@' }
        default { throw "devagotchi: no devagotchi build for $arch" }
    }
    if (-not $sum) { throw "devagotchi: $hub has no $target build" }
    $work = Join-Path ([IO.Path]::GetTempPath()) ('devagotchi-add-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $work | Out-Null
    try {
        $get = {
            param([string]$Name, [string]$Expected)
            $path = Join-Path $work $Name
            Invoke-WebRequest -UseBasicParsing -Uri "$hub/dist/$Name" -OutFile $path
            $actual = (Get-FileHash -Algorithm SHA256 -Path $path).Hash.ToLowerInvariant()
            if ($actual -ne $Expected) { throw "devagotchi: $Name does not match the checksum $hub gave; nothing installed" }
            $path
        }
        $installer = & $get 'install-devagotchi.ps1' '@SHA_INSTALLER_PS1@'
        $archive = "devagotchi-$target.zip"
        & $get $archive $sum | Out-Null
        [IO.File]::WriteAllText((Join-Path $work "$archive.sha256"), "$sum  $archive")
        # DEVAGOTCHI_ROOT chooses where it goes; otherwise the user's local app data.
        if ($env:DEVAGOTCHI_ROOT) { $root = $env:DEVAGOTCHI_ROOT } else { $root = Join-Path $env:LOCALAPPDATA 'Devagotchi' }
        Write-Host "devagotchi: installing devagotchi $version in $root and adding this PC to $hub as $name"
        $shell = (Get-Process -Id $PID).Path
        & $shell -NoProfile -ExecutionPolicy Bypass -File $installer -Version $version -ArtifactDir $work `
            -Root $root -Autostart -Hub $hub -Device $name -Connect -ExecPolicy account
        if ($LASTEXITCODE -ne 0) { throw "devagotchi: the installer failed ($LASTEXITCODE)" }
        Write-Host "devagotchi: done: $name is connected to $hub and starts at your logon. Tell your AI to use `"$name`"."
    } finally {
        Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
    }
}
