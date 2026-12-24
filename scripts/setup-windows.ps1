# What a Windows machine needs to work on this repository: looks for
# each thing, says what is missing and the command that puts it there.
# It changes nothing unless told to install.
#
#   powershell -ExecutionPolicy Bypass -File scripts/setup-windows.ps1
#
# The versions are not written here: Rust's is the one CI pins in
# .github/workflows/check.yml and Node's is .nvmrc's, so this cannot
# fall behind them. Windows PowerShell 5.1 runs it, since that is what
# a new machine has, and it is plain ASCII for the same reason.

$ErrorActionPreference = 'Continue'

$Usage = @'
usage: setup-windows.ps1 [--install] [--all] [-h | --help]

  (nothing)   say what is here and what is missing
  --install   also run the command for each needed thing that is missing
  --all       with --install, the things that are only useful as well
  -h, --help  this

Exits 0 when everything needed is here, 1 when something is not, and 2
when it was asked for something it does not know.
'@

# winget is told its own source each time: asked without one, it stops
# to have the Microsoft Store's terms agreed to.
$Root = Split-Path -Parent $PSScriptRoot
$BuildTools = 'winget install --id Microsoft.VisualStudio.2022.BuildTools -e --source winget ' +
  '--override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"'
$WebView2 = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'

# The Rust CI checks with, from the workflow's env.
function Get-PinnedRust([string] $Workflow) {
  if ($Workflow -match '(?m)^\s*RUST:\s*["'']?(\d+\.\d+\.\d+)["'']?\s*$') { return $Matches[1] }
  return $null
}

# The first line a command prints, or nothing where there is none. The
# Store's stand-in for Python is on the PATH and prints no version.
function Get-Said([string] $Command, [string[]] $Arguments) {
  if (-not (Get-Command $Command -ErrorAction SilentlyContinue)) { return $null }
  $said = & $Command @Arguments 2>$null
  if ($LASTEXITCODE -ne 0) { return $null }
  return (@($said) -join "`n")
}

function New-Found([string] $Name, [bool] $Needed, [string] $Why, $Have, [string] $Fix) {
  [pscustomobject]@{ Name = $Name; Needed = $Needed; Why = $Why; Have = $Have; Fix = $Fix }
}

function Find-Git {
  New-Found 'Git' $true 'the repository, and the shell Claude Code uses' `
    (Get-Said 'git' @('--version')) 'winget install --id Git.Git -e --source winget'
}

function Find-Node([string] $Want) {
  $have = Get-Said 'node' @('--version')
  if ($have -and $have -notmatch "^v$Want\.") { $have = $null }
  New-Found "Node $Want" $true 'every script, and the page tests' $have `
    "winget install --id OpenJS.NodeJS.$Want -e --source winget"
}

function Find-Rustup {
  New-Found 'rustup' $true 'installs the Rust that CI checks with' `
    (Get-Said 'rustup' @('--version')) 'winget install --id Rustlang.Rustup -e --source winget'
}

# Looked for in the lists rustup keeps, and not by running it: asked to
# run a toolchain it does not have, rustup goes and gets it.
function Find-Rust([string] $Want) {
  $have = $null
  $kept = Get-Said 'rustup' @('toolchain', 'list')
  if ($kept -match "(?m)^$([regex]::Escape($Want))-x86_64-pc-windows-msvc") {
    $parts = Get-Said 'rustup' @('component', 'list', '--toolchain', $Want, '--installed')
    if ($parts -match '(?m)^clippy' -and $parts -match '(?m)^rustfmt') {
      $have = "$Want with clippy and rustfmt"
    }
  }
  New-Found "Rust $Want" $true 'the version CI checks with' $have `
    "rustup toolchain install $Want --profile minimal -c clippy,rustfmt"
}

function Find-RustHere([string] $Want) {
  $have = Get-Said 'rustup' @('show', 'active-toolchain')
  if ($have -notmatch "^$([regex]::Escape($Want))-") { $have = $null }
  New-Found "Rust $Want is used here" $true 'the check stops on any other' $have `
    "rustup override set $Want"
}

function Find-Linker {
  $have = $null
  $where = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
  if (Test-Path $where) {
    $at = & $where -latest -products * -property installationPath `
      -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64
    if ($at) { $have = @($at)[0] }
  }
  New-Found 'C++ build tools' $true 'the linker Rust uses on Windows' $have $BuildTools
}

# The places scripts/lib/browser.js looks.
function Find-Browser {
  $places = @(
    $env:BROWSER
    'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'
    'C:\Program Files\Microsoft\Edge\Application\msedge.exe'
    'C:\Program Files\Google\Chrome\Application\chrome.exe'
  )
  $have = $places | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
  New-Found 'Edge or Chrome' $true 'the page tests, the screenshots and the manuals' $have `
    'winget install --id Microsoft.Edge -e --source winget'
}

function Find-WebView2 {
  $keys = @(
    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$WebView2"
    "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$WebView2"
    "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$WebView2"
  )
  $have = $keys |
    ForEach-Object { (Get-ItemProperty -Path $_ -ErrorAction SilentlyContinue).pv } |
    Where-Object { $_ -and $_ -ne '0.0.0.0' } | Select-Object -First 1
  New-Found 'WebView2' $true 'what every editor is drawn in' $have `
    'winget install --id Microsoft.EdgeWebView2Runtime -e --source winget'
}

function Find-Packages {
  $have = $null
  if (Test-Path (Join-Path $Root 'node_modules\mvt')) { $have = 'node_modules' }
  New-Found 'npm packages' $true 'the test runner' $have 'npm ci'
}

function Find-Gh {
  $have = Get-Said 'gh' @('--version')
  if ($have) { $have = ($have -split "`n")[0] }
  New-Found 'GitHub CLI' $false 'pull requests, CI logs and the validators' $have `
    'winget install --id GitHub.cli -e --source winget'
}

function Find-GhLogin {
  $have = $null
  if (Get-Command gh -ErrorAction SilentlyContinue) {
    & gh auth status *> $null
    if ($LASTEXITCODE -eq 0) { $have = 'signed in' }
  }
  New-Found 'GitHub sign in' $false 'the same' $have 'gh auth login'
}

# Kept in tools/, where CI puts them and git does not look.
function Find-Validator([string] $Name, [string] $Repo, [string] $Pattern) {
  $tools = Join-Path $Root 'tools'
  $have = $null
  if (Test-Path $tools) {
    $have = Get-ChildItem $tools -Recurse -Filter "$Name.exe" |
      Select-Object -First 1 -ExpandProperty FullName
  }
  New-Found $Name $false 'validates a built plugin as CI does' $have `
    "gh release download --repo $Repo --pattern `"$Pattern`" --dir tools --skip-existing; Get-ChildItem tools -Filter *.zip | ForEach-Object { Expand-Archive `$_.FullName -DestinationPath tools -Force }"
}

function Find-Python {
  $have = Get-Said 'python' @('-c', 'import sys, numpy, scipy; print(sys.version.split()[0], numpy.__version__, scipy.__version__)')
  if ($have) { $have = "Python, numpy, scipy $have" }
  New-Found 'Python with numpy and scipy' $false 'cutting recordings to measure on' $have `
    'winget install --id Python.Python.3.13 -e --source winget; python -m pip install numpy scipy'
}

function Find-Ffmpeg {
  $have = Get-Said 'ffmpeg' @('-version')
  if ($have) { $have = ($have -split "`n")[0] }
  New-Found 'ffmpeg' $false 'the same' $have 'winget install --id Gyan.FFmpeg -e --source winget'
}

# The debug build of the whole line-up came to 17 GB at forty-two
# plugins, and a release build is as much again.
function Find-Room {
  $free = [math]::Floor((Get-Item $Root).PSDrive.Free / 1GB)
  $have = $null
  if ($free -ge 40) { $have = "$free GB free" }
  New-Found '40 GB of room' $false 'the whole line-up built, twice over' $have `
    "# $free GB is free on this drive: cargo clean, or CARGO_TARGET_DIR on another"
}

# In the order they have to be put right: rustup before Rust, Node
# before npm's packages.
function Find-All {
  $rust = Get-PinnedRust (Get-Content (Join-Path $Root '.github/workflows/check.yml') -Raw)
  $node = (Get-Content (Join-Path $Root '.nvmrc') -Raw).Trim()
  Find-Git
  Find-Node $node
  Find-Rustup
  Find-Rust $rust
  Find-RustHere $rust
  Find-Linker
  Find-Browser
  Find-WebView2
  Find-Packages
  Find-Gh
  Find-GhLogin
  Find-Validator 'pluginval' 'Tracktion/pluginval' '*Windows*.zip'
  Find-Validator 'clap-validator' 'free-audio/clap-validator' '*windows*'
  Find-Python
  Find-Ffmpeg
  Find-Room
}

function Show-Found($Found) {
  foreach ($one in $Found) {
    if ($one.Have) {
      Write-Host ("  ok       {0}: {1}" -f $one.Name, $one.Have)
      continue
    }
    $state = 'useful '
    if ($one.Needed) { $state = 'MISSING' }
    Write-Host ("  {0}  {1}: {2}" -f $state, $one.Name, $one.Why)
    Write-Host ("             {0}" -f $one.Fix)
  }
}

# What a fresh install put on the PATH, which this window has not seen.
# It goes last: what this window was already using stays in use.
function Update-Path {
  $env:Path = @(
    $env:Path
    [Environment]::GetEnvironmentVariable('Path', 'Machine')
    [Environment]::GetEnvironmentVariable('Path', 'User')
  ) -join ';'
}

function Install-Missing($Found) {
  foreach ($one in $Found | Where-Object { -not $_.Have -and $_.Fix -notmatch '^#' }) {
    Write-Host "`nsetup-windows: $($one.Name)`n  $($one.Fix)"
    Invoke-Expression $one.Fix
    Update-Path
  }
}

function Invoke-Main([string[]] $Given) {
  $known = @('--install', '--all', '-h', '--help')
  $strange = @($Given | Where-Object { $_ -and $known -notcontains $_ })
  if ($strange.Count) {
    Write-Host "setup-windows: does not know $($strange -join ', ')`n`n$Usage"
    return 2
  }
  if ($Given -contains '-h' -or $Given -contains '--help') {
    Write-Host $Usage
    return 0
  }
  if ($env:OS -ne 'Windows_NT') {
    Write-Host 'setup-windows: this is for Windows'
    return 2
  }

  Push-Location $Root
  try {
    Write-Host 'setup-windows: looking'
    $found = @(Find-All)
    Show-Found $found
    if ($Given -contains '--install') {
      $wanted = @($found | Where-Object { $_.Needed -or $Given -contains '--all' })
      Install-Missing $wanted | Out-Host
      Write-Host "`nsetup-windows: looking again"
      $found = @(Find-All)
      Show-Found $found
    }
    $short = @($found | Where-Object { $_.Needed -and -not $_.Have })
    if ($short.Count) {
      Write-Host "`nsetup-windows: $($short.Count) needed and not here"
      if ($Given -contains '--install') {
        Write-Host 'If it was just installed, open a new terminal and run this again.'
      } else {
        Write-Host 'Run it with --install, or run the commands above.'
      }
      return 1
    }
    Write-Host "`nsetup-windows: ready. Next: npm run check"
    return 0
  } finally {
    Pop-Location
  }
}

# Dot-sourced, it only brings its functions.
if ($MyInvocation.InvocationName -ne '.') { exit (Invoke-Main $args) }
