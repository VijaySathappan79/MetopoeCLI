#requires -Version 5.1
<#
.SYNOPSIS
    Install SNAKE // 3310 on Windows x64.

.DESCRIPTION
    Resolves the latest (or requested) published GitHub Release through the
    GitHub API, verifies that the expected Windows asset exists in that
    release, downloads it, verifies the downloaded size against the asset
    metadata, and installs snake3310.exe to
    %LOCALAPPDATA%\Programs\snake3310. No Rust toolchain is required.

    A release must actually be published first (see the Releases page).
    Maintainers publish one by pushing a version tag such as v1.0.0, which
    triggers .github/workflows/release.yml.

.EXAMPLE
    irm https://raw.githubusercontent.com/VijaySathappan79/MetopoeCLI/main/install.ps1 | iex

.EXAMPLE
    .\install.ps1 -Version 1.0.0
#>
[CmdletBinding()]
param(
    [string]$Version = "latest",
    [string]$InstallDir = "",
    [switch]$NoPath
)

$ErrorActionPreference = "Stop"

$Repo = "VijaySathappan79/MetopoeCLI"
$ApiBase = "https://api.github.com"
$AssetName = "snake3310-x86_64-pc-windows-msvc.zip"

if (-not $InstallDir) {
    $InstallDir = Join-Path $env:LOCALAPPDATA "Programs\snake3310"
}
$ExePath = Join-Path $InstallDir "snake3310.exe"

function Write-Step([string]$Message) {
    Write-Host "  $Message" -ForegroundColor DarkGray
}

function Fail([string]$Message) {
    Write-Host ""
    Write-Host "  INSTALL FAILED" -ForegroundColor Red
    Write-Host "  $Message" -ForegroundColor Red
    Write-Host ""
    throw $Message
}

Write-Host ""
Write-Host "  SNAKE // 3310" -ForegroundColor Green
Write-Host "  the classic never dies." -ForegroundColor DarkGray
Write-Host ""

# ---------------------------------------------------------------------------
# OS / architecture detection (Windows x64 only)
# ---------------------------------------------------------------------------

if (-not [Environment]::Is64BitOperatingSystem) {
    Fail "SNAKE // 3310 ships 64-bit Windows binaries only, and this is a 32-bit Windows installation."
}

$Arch = $env:PROCESSOR_ARCHITEW6432
if (-not $Arch) {
    $Arch = $env:PROCESSOR_ARCHITECTURE
}
if ($Arch -ne "AMD64") {
    Fail "Unsupported architecture '$Arch'. Only Windows x64 (AMD64) is supported."
}

[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

# ---------------------------------------------------------------------------
# Resolve the release and verify the expected asset via the GitHub API
# ---------------------------------------------------------------------------

if ($Version -eq "latest") {
    $ApiUrl = "$ApiBase/repos/$Repo/releases/latest"
}
else {
    $Tag = $Version.Trim()
    if (-not $Tag.StartsWith("v")) {
        $Tag = "v$Tag"
    }
    $ApiUrl = "$ApiBase/repos/$Repo/releases/tags/$Tag"
}

Write-Step "Release: $Version"
Write-Step "Looking up $AssetName in https://github.com/$Repo/releases ..."

try {
    $Release = Invoke-RestMethod -Uri $ApiUrl -UseBasicParsing -Headers @{
        "User-Agent" = "snake3310-installer"
        "Accept"     = "application/vnd.github+json"
    } -ErrorAction Stop
}
catch {
    $Status = $null
    if ($_.Exception.Response) {
        $Status = [int]$_.Exception.Response.StatusCode
    }
    if ($Status -eq 404) {
        Fail "No published GitHub release was found for $Repo (requested: $Version). A release must be published before the one-command installer can work: see https://github.com/$Repo/releases"
    }
    Fail "Could not query the GitHub release API ($ApiUrl): $($_.Exception.Message)"
}

$Asset = $Release.assets | Where-Object { $_.name -eq $AssetName } | Select-Object -First 1
if (-not $Asset) {
    $Available = ($Release.assets | ForEach-Object { $_.name }) -join ", "
    if (-not $Available) {
        $Available = "(none)"
    }
    Fail "Release $($Release.tag_name) does not contain $AssetName. Available assets: $Available. See https://github.com/$Repo/releases/tag/$($Release.tag_name)"
}

$Url = $Asset.browser_download_url
if (-not $Url -or -not $Url.StartsWith("http")) {
    Fail "The GitHub API returned an invalid download URL for $AssetName."
}
$ExpectedSize = [long]$Asset.size

$TempDir = Join-Path ([IO.Path]::GetTempPath()) ("snake3310-" + [Guid]::NewGuid().ToString("N"))

try {
    New-Item -ItemType Directory -Path $TempDir -Force | Out-Null
    $ZipPath = Join-Path $TempDir "snake3310.zip"

    Write-Step "Downloading $Url ..."
    try {
        Invoke-WebRequest -Uri $Url -OutFile $ZipPath -UseBasicParsing -Headers @{
            "User-Agent" = "snake3310-installer"
        } -ErrorAction Stop
    }
    catch {
        Fail "Could not download $Url : $($_.Exception.Message)"
    }

    $ActualSize = (Get-Item -LiteralPath $ZipPath).Length
    if ($ActualSize -le 0) {
        Fail "The downloaded file is empty."
    }
    if ($ExpectedSize -gt 0 -and $ActualSize -ne $ExpectedSize) {
        Fail "Downloaded file size mismatch (expected $ExpectedSize bytes, got $ActualSize bytes). The download may be incomplete or corrupted; please retry."
    }

    Write-Step "Unpacking..."
    $ExtractDir = Join-Path $TempDir "unpack"
    try {
        Expand-Archive -LiteralPath $ZipPath -DestinationPath $ExtractDir -Force -ErrorAction Stop
    }
    catch {
        Fail "Could not unpack the release archive: $($_.Exception.Message)"
    }

    $Exe = Get-ChildItem -Path $ExtractDir -Recurse -Filter "snake3310.exe" |
        Select-Object -First 1
    if (-not $Exe) {
        Fail "The release archive did not contain snake3310.exe."
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Copy-Item -LiteralPath $Exe.FullName -Destination $ExePath -Force

    if (-not $NoPath) {
        $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
        $Parts = @()
        if ($UserPath) {
            $Parts = @($UserPath -split ";" | Where-Object { $_ -ne "" })
        }

        $AlreadyOnPath = $false
        foreach ($Part in $Parts) {
            if ($Part.TrimEnd("\") -ieq $InstallDir.TrimEnd("\")) {
                $AlreadyOnPath = $true
            }
        }

        if (-not $AlreadyOnPath) {
            $NewPath = ($Parts + $InstallDir) -join ";"
            [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
            $env:Path = $env:Path + ";" + $InstallDir
            Write-Step "Added the install directory to your user PATH."
        }
    }

    Write-Host ""
    Write-Host "  Installed to $InstallDir" -ForegroundColor Green

    try {
        $InstalledVersion = & $ExePath --version
        Write-Host "  $InstalledVersion" -ForegroundColor Green
    }
    catch {
        Write-Step "Installed, but the version check could not run."
    }

    Write-Host ""
    Write-Host "  Start playing:  snake3310" -ForegroundColor White
    Write-Host "  If the command is not found, open a new terminal." -ForegroundColor DarkGray
    Write-Host ""
}
finally {
    Remove-Item -LiteralPath $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}
