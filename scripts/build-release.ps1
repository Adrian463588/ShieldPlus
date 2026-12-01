$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot
try {
    Write-Host "Building release shieldplus-service..."
    cargo build --release --locked -p shieldplus-service
    if ($LASTEXITCODE -ne 0) { throw "shieldplus-service release build failed." }

    $BinDir = Join-Path $RepoRoot "apps/desktop/src-tauri/bin"
    New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
    Copy-Item -LiteralPath (Join-Path $RepoRoot "target/release/shieldplus-service.exe") `
              -Destination (Join-Path $BinDir "shieldplus-service-x86_64-pc-windows-msvc.exe") -Force

    Write-Host "Building release desktop NSIS installer..."
    npm --prefix apps/desktop run tauri:release
    if ($LASTEXITCODE -ne 0) { throw "tauri:release failed." }

    $RevRel = if ($env:SHIELDPLUS_REVISION_DIR) { $env:SHIELDPLUS_REVISION_DIR } else { "revisions/Revision_14" }
    $EvidenceDir = Join-Path $RepoRoot (Join-Path $RevRel "evidence")
    New-Item -ItemType Directory -Force -Path $EvidenceDir | Out-Null

    $Artifacts = @(
        (Join-Path $RepoRoot "target/release/shieldplus-desktop.exe"),
        (Join-Path $RepoRoot "target/release/shieldplus-service.exe"),
        (Get-ChildItem -LiteralPath (Join-Path $RepoRoot "target/release/bundle/nsis") -Filter "ShieldPlus_*_x64-setup.exe" | Select-Object -First 1).FullName
    ) | Where-Object { $_ -and (Test-Path -LiteralPath $_) }

    $Lines = foreach ($File in $Artifacts) {
        $Hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $File).Hash.ToLowerInvariant()
        $Size = (Get-Item -LiteralPath $File).Length
        $Name = Split-Path -Leaf $File
        "$Hash  $Name  ($Size bytes)"
    }
    $OutFile = Join-Path $EvidenceDir "SHA256SUMS.txt"
    $Lines | Set-Content -LiteralPath $OutFile -Encoding UTF8
    Write-Host "Wrote checksums to $OutFile"
    $Lines | Write-Host
}
finally {
    Pop-Location
}
