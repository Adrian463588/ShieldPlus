param(
    [string] $SourceDirectory = (Split-Path -Parent $PSScriptRoot),
    [string] $EvidenceDirectory = 'target/release-evidence',
    [ValidatePattern('^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$')]
    [string] $ProductVersion
)

$ErrorActionPreference = 'Stop'
$RepoRoot = (Resolve-Path -LiteralPath $SourceDirectory).Path
Push-Location $RepoRoot
try {
    $target = if ($env:CARGO_TARGET_DIR) { [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR) } else { Join-Path $RepoRoot 'target' }
    $env:CARGO_TARGET_DIR = $target
    $EvidenceDir = [IO.Path]::GetFullPath($EvidenceDirectory)
    New-Item -ItemType Directory -Force -Path $EvidenceDir | Out-Null

    Write-Host "Building release shieldplus-service..."
    cargo build --release --locked -p shieldplus-service
    if ($LASTEXITCODE -ne 0) { throw "shieldplus-service release build failed." }

    $BinDir = Join-Path $RepoRoot "apps/desktop/src-tauri/bin"
    New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
    Copy-Item -LiteralPath (Join-Path $target 'release/shieldplus-service.exe') `
              -Destination (Join-Path $BinDir "shieldplus-service-x86_64-pc-windows-msvc.exe") -Force

    Write-Host "Building release desktop NSIS installer..."
    $arguments = @()
    if ($ProductVersion) {
        $override = Join-Path $EvidenceDir 'bundle-version.json'
        @{ version = $ProductVersion } | ConvertTo-Json -Compress | Set-Content -LiteralPath $override -Encoding utf8
        $arguments = @('--config', $override)
    }
    npm --prefix apps/desktop run tauri:release -- @arguments -- --locked
    if ($LASTEXITCODE -ne 0) { throw "tauri:release failed." }

    if (!$ProductVersion) {
        $ProductVersion = (Get-Content -Raw -LiteralPath 'apps/desktop/src-tauri/tauri.conf.json' | ConvertFrom-Json).version
    }

    $Artifacts = @(
        (Join-Path $target 'release/shieldplus-desktop.exe'),
        (Join-Path $target 'release/shieldplus-service.exe'),
        (Join-Path $target "release/bundle/nsis/ShieldPlus_${ProductVersion}_x64-setup.exe")
    )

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

    $Resources = Get-ChildItem -LiteralPath @('resources/rules', 'resources/feeds', 'extensions/shieldplus-browser') -Recurse -File
    $Resources | Sort-Object FullName | ForEach-Object {
        $name = [IO.Path]::GetRelativePath($RepoRoot, $_.FullName).Replace('\', '/')
        $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $_.FullName).Hash.ToLowerInvariant()
        "$hash  $name"
    } | Set-Content -LiteralPath (Join-Path $EvidenceDir 'BUNDLED-RESOURCES.sha256') -Encoding utf8
}
finally {
    Pop-Location
}
