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

    $PrefixLen = $RepoRoot.TrimEnd('\', '/').Length + 1
    $Resources = Get-ChildItem -LiteralPath @('resources/rules', 'resources/feeds', 'extensions/shieldplus-browser') -Recurse -File
    $ResourceManifest = Join-Path $EvidenceDir 'BUNDLED-RESOURCES.sha256'
    $Resources | Sort-Object FullName | ForEach-Object {
        $name = $_.FullName.Substring($PrefixLen).Replace('\', '/')
        $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $_.FullName).Hash.ToLowerInvariant()
        "$hash  $name"
    } | Set-Content -LiteralPath $ResourceManifest -Encoding utf8

    $PortableRoot = Join-Path $target 'release/bundle/portable'
    $PortableDir = Join-Path $PortableRoot "ShieldPlus_${ProductVersion}_x64-portable"
    $PortableZip = Join-Path $PortableRoot "ShieldPlus_${ProductVersion}_x64-portable.zip"
    if (Test-Path -LiteralPath $PortableDir) { Remove-Item -LiteralPath $PortableDir -Recurse -Force }
    if (Test-Path -LiteralPath $PortableZip) { Remove-Item -LiteralPath $PortableZip -Force }
    New-Item -ItemType Directory -Force -Path $PortableDir | Out-Null
    Copy-Item -LiteralPath (Join-Path $target 'release/shieldplus-desktop.exe') -Destination $PortableDir -Force
    Copy-Item -LiteralPath (Join-Path $target 'release/shieldplus-service.exe') -Destination $PortableDir -Force
    Copy-Item -LiteralPath 'resources' -Destination (Join-Path $PortableDir 'resources') -Recurse -Force
    New-Item -ItemType Directory -Force -Path (Join-Path $PortableDir 'extensions') | Out-Null
    Copy-Item -LiteralPath 'extensions/shieldplus-browser' -Destination (Join-Path $PortableDir 'extensions/shieldplus-browser') -Recurse -Force
    Copy-Item -LiteralPath 'LICENSE' -Destination $PortableDir -Force
    Copy-Item -LiteralPath 'README.md' -Destination $PortableDir -Force
    Copy-Item -LiteralPath $ResourceManifest -Destination $PortableDir -Force
    Compress-Archive -Path (Join-Path $PortableDir '*') -DestinationPath $PortableZip -CompressionLevel Optimal -Force

    $Artifacts = @(
        (Join-Path $target 'release/shieldplus-desktop.exe'),
        (Join-Path $target 'release/shieldplus-service.exe'),
        (Join-Path $target "release/bundle/nsis/ShieldPlus_${ProductVersion}_x64-setup.exe"),
        $PortableZip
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
}
finally {
    Pop-Location
}
