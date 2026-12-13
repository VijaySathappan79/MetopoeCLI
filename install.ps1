#requires -Version 5.1
<#
.SYNOPSIS
    Install SNAKE // 3310 on Windows.

.DESCRIPTION
    Downloads the latest (or requested) release binary and installs it to
    %LOCALAPPDATA%\Programs\snake3310. No Rust toolchain is required.

.EXAMPLE
    irm https://raw.githubusercontent.com/USERNAME/snake-3310/main/install.ps1 | iex

.EXAMPLE
    .\install.ps1 -Version 1.0.0
#>
[CmdletBinding()]
param(
    [string]$Version = "latest",
    [switch]$NoPath
)

$ErrorActionPreference = "Stop"

# Change these two lines when you publish the repository.
$Repo = "USERNAME/snake-3310"
$AssetName = "snake3310-x86_64-pc-windows-msvc.zip"

$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\snake3310"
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

if (-not [Environment]::Is64BitOperatingSystem) {
    Fail "SNAKE // 3310 ships 64-bit Windows binaries only."
}

[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

if ($Version -eq "latest") {
    $BaseUrl = "https://github.com/$Repo/releases/latest/download"
}
else {
    $Tag = $Version.Trim()
    if (-not $Tag.StartsWith("v")) {
        $Tag = "v$Tag"
    }
    $BaseUrl = "https://github.com/$Repo/releases/download/$Tag"
}

$Url = "$BaseUrl/$AssetName"
$TempDir = Join-Path ([IO.Path]::GetTempPath()) ("snake3310-" + [Guid]::NewGuid().ToString("N"))

Write-Step "Release: $Version"
Write-Step "Target:  $AssetName"

try {
    New-Item -ItemType Directory -Path $TempDir -Force | Out-Null
    $ZipPath = Join-Path $TempDir "snake3310.zip"

    Write-Step "Downloading..."
    try {
        Invoke-WebRequest -Uri $Url -OutFile $ZipPath -UseBasicParsing -Headers @{
            "User-Agent" = "snake3310-installer"
        }
    }
    catch {
        Fail "Could not download $Url. Check that a release exists at https://github.com/$Repo/releases."
    }

    Write-Step "Unpacking..."
    $ExtractDir = Join-Path $TempDir "unpack"
    Expand-Archive -LiteralPath $ZipPath -DestinationPath $ExtractDir -Force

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
