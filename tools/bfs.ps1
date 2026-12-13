<#
.SYNOPSIS
  bfs for Windows: build the LosOS installer from source, with or without
  the edge, and put the ISO in a Windows folder.

.DESCRIPTION
  There is no native Windows Nix, so the build runs elsewhere:
    1. In WSL2, when a WSL distribution is installed. Nix is installed into
       it (single-user, with your consent) when it is missing. The ISO is
       copied straight to -OutDir through /mnt/<drive>.
    2. Otherwise in the same pinned container `losos bfs` uses on Linux,
       under Podman Desktop or Docker Desktop.
    3. With neither, it prints how to get one and stops.
  `-Edge true` (the default) builds the installer whose boxes can use an
  edge; `-Edge false` the edgeless one (handbook: in-depth/edgeless).

.EXAMPLE
  .\bfs.ps1 -Edge false
  bfs.cmd -Edge false -OutDir D:\isos
#>
[CmdletBinding()]
param(
  # true or false; anything else is refused. Default: true.
  [string]$Edge = 'true',
  # The source nix builds. Default: the published repository.
  [string]$Flake = 'github:dasmatus/losos',
  # Where the ISO goes. Default: your Downloads folder.
  [string]$OutDir = (Join-Path $HOME 'Downloads'),
  # Skip WSL and use the container even where WSL is installed.
  [switch]$NoWsl,
  # Install Nix into the WSL distribution without asking.
  [switch]$Yes,
  # Print what would run and stop.
  [switch]$DryRun,
  # Act as on Windows: pick between WSL2 and a container. bfs.ps1 is for
  # Windows; run elsewhere with no -Windows it uses the container route.
  [switch]$Windows
)

# Kept in step with admin-ui/tui/src/bfs.rs (IMAGE, STORE_VOLUME,
# CONTAINER_SCRIPT, the two attributes).
$BfsImage = 'docker.io/nixos/nix:2.35.6@sha256:b49cb33f3a7e5cf3933ad8774529de0e3807ec5cf54987aa7ccdfb49f2fc55ed'
$BfsVolume = 'losos-bfs-nix'
$BfsContainerScript = 'set -eu; out=$(nix --extra-experimental-features ''nix-command flakes'' build "$1" --print-out-paths -L --no-link); for f in "$out"/iso/*.iso; do cp "$f" /out/; echo "/out/${f##*/}"; done'

function ConvertTo-BfsEdge([string]$Value) {
  switch -CaseSensitive ($Value) {
    'true' { return $true }
    'false' { return $false }
    default { throw "'$Value' is not a boolean: -Edge takes true or false" }
  }
}

# Windows, including Windows PowerShell 5.1, which has no $IsWindows.
function Test-BfsOnWindows {
  param(
    [Alias('IsWindows')]
    [bool]$OnWindows = [bool]$IsWindows,
    [Alias('PSEdition')]
    [string]$Edition = [string]($PSVersionTable.PSEdition),
    [string]$OS = [string]$env:OS
  )
  return $OnWindows -or $Edition -eq 'Desktop' -or $OS -eq 'Windows_NT'
}

function Get-BfsAttr([bool]$WithEdge) {
  if ($WithEdge) { 'nixosConfigurations.iso.config.system.build.isoImage' }
  else { 'nixosConfigurations.iso-edgeless.config.system.build.isoImage' }
}

# wsl when a distribution is there (and not refused), else a container
# engine, else none.
function Select-BfsRoute([bool]$WslReady, [string]$Engine, [bool]$NoWsl) {
  if ($WslReady -and -not $NoWsl) { return 'wsl' }
  if ($Engine) { return 'container' }
  return 'none'
}

# C:\Users\me\Downloads -> /mnt/c/Users/me/Downloads
function ConvertTo-BfsWslPath([string]$WindowsPath) {
  if ($WindowsPath -notmatch '^([A-Za-z]):[\\/](.*)$') {
    throw "$WindowsPath is not a drive path (like C:\Users\you\Downloads)"
  }
  $drive = $Matches[1].ToLowerInvariant()
  $rest = $Matches[2] -replace '\\', '/'
  return "/mnt/$drive/$rest".TrimEnd('/')
}

function Get-BfsWslScript([string]$Target, [string]$WslOut, [bool]$InstallNix) {
  $install = if ($InstallNix) {
    'command -v nix >/dev/null 2>&1 || [ -e "$HOME/.nix-profile/etc/profile.d/nix.sh" ] || curl -fsSL https://nixos.org/nix/install | sh -s -- --no-daemon; '
  } else { '' }
  return "set -eu; $install" +
    '[ -e "$HOME/.nix-profile/etc/profile.d/nix.sh" ] && . "$HOME/.nix-profile/etc/profile.d/nix.sh"; ' +
    'command -v nix >/dev/null 2>&1 || { echo "bfs: Nix is not installed in this WSL distribution; run bfs again with -Yes" >&2; exit 3; }; ' +
    "out=`$(nix --extra-experimental-features 'nix-command flakes' build '$Target' --print-out-paths -L --no-link); " +
    "mkdir -p '$WslOut'; for f in `"`$out`"/iso/*.iso; do cp `"`$f`" '$WslOut/'; echo `"ISO: `${f##*/}`"; done"
}

# A script as one base64 word, safe on any native command line.
function ConvertTo-BfsPayload([string]$Script) {
  return [Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes($Script))
}

# One shell argument: unpack the payload to /tmp/bfs.sh and run it with $ScriptArgs.
function Get-BfsShellLine([string]$Script, [string[]]$ScriptArgs) {
  foreach ($arg in $ScriptArgs) {
    if ($null -eq $arg) { throw "bfs: script argument is null" }
    if ($arg -match '\s' -or $arg.Contains('"') -or $arg.Contains("'")) {
      throw "bfs: script argument contains whitespace or a quote: '$arg'"
    }
  }
  $payload = ConvertTo-BfsPayload $Script
  $tail = ''
  if ($ScriptArgs -and $ScriptArgs.Count -gt 0) { $tail = ' ' + ($ScriptArgs -join ' ') }
  return "echo $payload | base64 -d > /tmp/bfs.sh && sh /tmp/bfs.sh$tail"
}

function Get-BfsContainerArgs([string]$Target, [string]$Out) {
  return @('run', '--rm', '-v', "${BfsVolume}:/nix", '-v', "${Out}:/out", $BfsImage,
    'sh', '-c', (Get-BfsShellLine $BfsContainerScript @($Target)))
}

function Find-BfsEngine {
  foreach ($name in 'podman', 'docker') {
    $cmd = Get-Command $name -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
  }
  return $null
}

function Test-BfsWsl {
  if (-not (Get-Command wsl.exe -ErrorAction SilentlyContinue)) { return $false }
  # wsl -l -q prints UTF-16; any non-empty name is a distribution.
  $list = (& wsl.exe -l -q 2>$null) -replace "`0", '' | Where-Object { $_.Trim() }
  return [bool]$list
}

function Invoke-Bfs {
  $withEdge = ConvertTo-BfsEdge $Edge
  $target = "$Flake#$(Get-BfsAttr $withEdge)"
  $kind = if ($withEdge) { 'edge-capable' } else { 'edgeless' }
  Write-Host "Building the $kind LosOS installer from $Flake"
  # Only Windows has WSL; on Linux or macOS wsl is absent anyway.
  $onWindows = $Windows.IsPresent -or (Test-BfsOnWindows)
  $route = Select-BfsRoute ($onWindows -and (Test-BfsWsl)) (Find-BfsEngine) $NoWsl.IsPresent
  switch ($route) {
    'wsl' {
      $install = $Yes.IsPresent
      if (-not $install -and -not $DryRun) {
        $check = 'command -v nix || [ -e "$HOME/.nix-profile/etc/profile.d/nix.sh" ] && echo yes'
        $has = & wsl.exe --exec sh -lc (Get-BfsShellLine $check @())
        if (-not $has) {
          $answer = Read-Host 'Nix is not in your WSL distribution. Install it there now (single-user, from nixos.org)? [y/N]'
          $install = $answer -match '^[yY]'
        }
      }
      $out = if ($DryRun) { $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDir) } else { Resolve-BfsDir $OutDir }
      $script = Get-BfsWslScript $target (ConvertTo-BfsWslPath $out) $install
      $line = Get-BfsShellLine $script @()
      if ($DryRun) { Write-Host "wsl.exe --exec sh -lc '$line'"; return 0 }
      & wsl.exe --exec sh -lc $line
      if ($LASTEXITCODE -ne 0) { Write-Error "nix build failed (exit $LASTEXITCODE)."; return 1 }
      Write-Host "Copied to $OutDir"
      return 0
    }
    'container' {
      $engine = Find-BfsEngine
      $out = if ($DryRun) { $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDir) } else { Resolve-BfsDir $OutDir }
      $engineArgs = Get-BfsContainerArgs $target $out
      if ($DryRun) { Write-Host "$(Split-Path -Leaf $engine) $($engineArgs -join ' ')"; return 0 }
      & $engine @engineArgs
      if ($LASTEXITCODE -ne 0) { Write-Error "nix build failed (exit $LASTEXITCODE)."; return 1 }
      Write-Host "Copied to $out"
      return 0
    }
    default {
      if ($DryRun) {
        Write-Host 'No WSL2, Podman or Docker: bfs would print how to install WSL2 or Docker and stop.'
        return 1
      }
      Write-Host @'
bfs needs somewhere to run Nix, and Windows has no native Nix. Either:
  1. WSL2 (recommended): open PowerShell as administrator, run
       wsl --install
     restart, finish setting up Ubuntu, then run bfs again.
  2. Docker Desktop (https://docs.docker.com/desktop/setup/install/windows-install/)
     or Podman Desktop (https://podman-desktop.io), started, then run bfs again.
'@
      return 1
    }
  }
}

function Resolve-BfsDir([string]$Dir) {
  New-Item -ItemType Directory -Force -Path $Dir | Out-Null
  return (Resolve-Path $Dir).Path
}

# Dot-sourced by tools/bfs.Tests.ps1 for the functions alone.
if ($MyInvocation.InvocationName -ne '.') {
  try { exit (Invoke-Bfs) }
  catch { Write-Error $_.Exception.Message; exit 2 }
}
