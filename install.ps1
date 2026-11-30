<#
FluidBudgeting installer for Windows. Per-user, no admin, safe to run again.

  irm https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/install.ps1 | iex
  & ([scriptblock]::Create((irm https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/install.ps1))) -Version 1.2.3
  ... -Uninstall            remove the app (your encrypted data stays unless -Purge)

Every download is checked against SHA256SUMS, and SHA256SUMS is checked against the
FluidBudgeting release key (OpenPGP, needs gpg from Gpg4win or Git for Windows) first.
#>
param(
  [string]$Version = "",
  [switch]$Uninstall,
  [switch]$Purge,
  [switch]$InsecureSkipSignature
)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$Repo = "Lin8x/FluidBudgeting"
$Fingerprint = "2D116D8599BEB88E4362DDCF90E9B8EB04331FA9"   # filled in by scripts/make-signing-keys.sh
$AppId = "io.github.lin8x.fluidbudgeting"
$AppDir = Join-Path $env:LOCALAPPDATA "FluidBudgeting"
$UserData = Join-Path $env:APPDATA $AppId
$Shortcut = Join-Path ([Environment]::GetFolderPath("Programs")) "FluidBudgeting.lnk"

function Say($m) { Write-Host $m -ForegroundColor Cyan }

if ($Uninstall -or $Purge) {
  Get-Process fluidbudgeting, FluidBudgeting -ErrorAction SilentlyContinue | Stop-Process -Force
  Remove-Item $AppDir, $Shortcut -Recurse -Force -ErrorAction SilentlyContinue
  $path = [Environment]::GetEnvironmentVariable("Path", "User")
  if ($path) { [Environment]::SetEnvironmentVariable("Path", (($path -split ";") | Where-Object { $_ -and $_ -ne $AppDir }) -join ";", "User") }
  if ($Purge) {
    Remove-Item $UserData -Recurse -Force -ErrorAction SilentlyContinue
    Say "FluidBudgeting and its data were removed."
  } else {
    Say "FluidBudgeting was removed. Your encrypted data is still in $UserData (use -Purge to delete it)."
  }
  return
}

$arch = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "arm64" } else { "x64" }
if ($arch -ne "x64") { Say "Windows on ARM runs the x64 build through emulation." }

if (-not $Version) {
  $Version = (Invoke-RestMethod "https://api.github.com/repos/$Repo/releases/latest").tag_name.TrimStart("v")
}
$Version = $Version.TrimStart("v")
$marker = Join-Path $AppDir ".version"
if ((Test-Path $marker) -and ((Get-Content $marker -Raw).Trim() -eq $Version)) {
  Say "FluidBudgeting $Version is already installed."
  return
}

$asset = "FluidBudgeting-windows-x64-portable.zip"
$base = "https://github.com/$Repo/releases/download/v$Version"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("fb-" + [Guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
try {
  Say "Downloading FluidBudgeting $Version..."
  foreach ($f in @($asset, "SHA256SUMS", "SHA256SUMS.asc")) {
    Invoke-WebRequest "$base/$f" -OutFile (Join-Path $tmp $f) -UseBasicParsing
  }

  # 1. The checksum list must be signed by the release key.
  if ($InsecureSkipSignature) {
    Say "Warning: skipping the signature check (-InsecureSkipSignature)."
  } elseif ($Fingerprint -eq "PENDING-KEY-GENERATION") {
    Say "Warning: this copy of install.ps1 has no release key yet; checking SHA-256 only."
  } else {
    $gpg = (Get-Command gpg -ErrorAction SilentlyContinue).Source
    if (-not $gpg) {
      foreach ($c in @("$env:ProgramFiles\Git\usr\bin\gpg.exe", "${env:ProgramFiles(x86)}\GnuPG\bin\gpg.exe", "$env:ProgramFiles\GnuPG\bin\gpg.exe")) { if (Test-Path $c) { $gpg = $c; break } }
    }
    if (-not $gpg) { throw "gpg is needed to verify the download. Install Gpg4win (winget install GnuPG.Gpg4win), or pass -InsecureSkipSignature." }
    $env:GNUPGHOME = Join-Path $tmp "gnupg"
    New-Item -ItemType Directory $env:GNUPGHOME | Out-Null
    $key = Join-Path $tmp "key.asc"
    try { Invoke-WebRequest "https://keys.openpgp.org/vks/v1/by-fingerprint/$Fingerprint" -OutFile $key -UseBasicParsing }
    catch { Invoke-WebRequest "https://raw.githubusercontent.com/$Repo/main/docs/release-key.asc" -OutFile $key -UseBasicParsing }
    & $gpg --batch --quiet --import $key 2>$null
    $fprs = & $gpg --batch --with-colons --fingerprint 2>$null
    if (-not ($fprs | Select-String -SimpleMatch "fpr:::::::::$Fingerprint`:")) { throw "The downloaded key doesn't match the release fingerprint." }
    $status = & $gpg --batch --status-fd 1 --verify (Join-Path $tmp "SHA256SUMS.asc") (Join-Path $tmp "SHA256SUMS") 2>$null
    if (-not ($status | Select-String -SimpleMatch "VALIDSIG $Fingerprint")) { throw "SHA256SUMS is not signed by the FluidBudgeting release key. Nothing was installed." }
    Say "Signature OK."
  }

  # 2. The file must match its line in the signed list.
  $line = Get-Content (Join-Path $tmp "SHA256SUMS") | Where-Object { $_ -match "^([0-9a-f]{64})\s+\*?$([regex]::Escape($asset))$" } | Select-Object -First 1
  if (-not $line) { throw "$asset is not listed in SHA256SUMS" }
  $want = ($line -split "\s+")[0]
  $got = (Get-FileHash (Join-Path $tmp $asset) -Algorithm SHA256).Hash.ToLower()
  if ($want -ne $got) { throw "Checksum mismatch for $asset. Nothing was installed." }
  Say "Checksum OK."

  Get-Process fluidbudgeting, FluidBudgeting -ErrorAction SilentlyContinue | Stop-Process -Force
  $new = "$AppDir.new"
  Remove-Item $new -Recurse -Force -ErrorAction SilentlyContinue
  Expand-Archive (Join-Path $tmp $asset) -DestinationPath $new
  # This copy is managed by install.ps1 (in-app updates use the signed installer flow).
  Remove-Item (Join-Path $new "portable.txt") -ErrorAction SilentlyContinue
  Remove-Item $AppDir -Recurse -Force -ErrorAction SilentlyContinue
  Move-Item $new $AppDir
  Set-Content $marker $Version

  $ws = New-Object -ComObject WScript.Shell
  $lnk = $ws.CreateShortcut($Shortcut)
  $lnk.TargetPath = Join-Path $AppDir "FluidBudgeting.exe"
  $lnk.WorkingDirectory = $AppDir
  $lnk.Save()

  $path = [Environment]::GetEnvironmentVariable("Path", "User")
  if (-not (($path -split ";") -contains $AppDir)) { [Environment]::SetEnvironmentVariable("Path", ($path.TrimEnd(";") + ";" + $AppDir).TrimStart(";"), "User") }

  Say "FluidBudgeting $Version is installed. Find it in the Start menu."
  Say "Windows SmartScreen may warn on first launch because the app isn't code-signed yet: choose More info > Run anyway."
} finally {
  Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
