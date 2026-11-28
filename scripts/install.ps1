$ErrorActionPreference = "Stop"

$Repo = "8b-is/aristotele"
$InstallDir = if ($env:ARISTOTELE_INSTALL_DIR) { $env:ARISTOTELE_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "aristotele\bin" }
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$BinPath = Join-Path $InstallDir "aristotele.exe"

Write-Host "[aristotele-install] Installing Aristotele for Windows..."
$Installed = $false

try {
    $Rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -UseBasicParsing
    $Tag = $Rel.tag_name
    if ($Tag) {
        $Asset = "aristotele-$Tag-x86_64-pc-windows-msvc.zip"
        $AssetUrl = "https://github.com/$Repo/releases/download/$Tag/$Asset"
        $TmpDir = Join-Path $env:TEMP ("aristotele-install-" + [Guid]::NewGuid().ToString("N"))
        New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null
        $ZipPath = Join-Path $TmpDir $Asset
        try {
            Invoke-WebRequest -Uri $AssetUrl -OutFile $ZipPath -UseBasicParsing
            Expand-Archive -Path $ZipPath -DestinationPath $TmpDir -Force
            $ExtractedExe = Join-Path $TmpDir "aristotele.exe"
            if (Test-Path $ExtractedExe) {
                Copy-Item -Force $ExtractedExe $BinPath
                $Installed = $true
                Write-Host "[aristotele-install] Installed prebuilt $Asset to $BinPath"
            }
        } catch {
            Write-Host "[aristotele-install] Prebuilt archive unavailable, falling back to cargo..."
        } finally {
            Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $TmpDir
        }
    }
} catch {
    Write-Host "[aristotele-install] GitHub release query unavailable, falling back to cargo..."
}

if (-not $Installed) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "No prebuilt Windows binary found and cargo is not installed. Install Rust from https://rustup.rs and retry."
    }
    cargo install --git "https://github.com/$Repo" aristotele-cli --force
    $CargoExe = Join-Path $env:USERPROFILE ".cargo\bin\aristotele.exe"
    if (Test-Path $CargoExe) {
        Copy-Item -Force $CargoExe $BinPath
    }
}

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if (-not ($UserPath -split ";" | Where-Object { $_ -eq $InstallDir })) {
    $NewPath = if ($UserPath) { "$UserPath;$InstallDir" } else { $InstallDir }
    [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
    $env:Path = "$env:Path;$InstallDir"
    Write-Host "[aristotele-install] Added $InstallDir to User PATH"
}

& $BinPath setup --non-interactive
Write-Host "[aristotele-install] Done! Restart your terminal and run: aristotele app (Web Studio) | aristotele tui (Terminal UI)"
