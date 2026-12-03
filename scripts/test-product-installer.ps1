param(
    [Parameter(Mandatory)][string] $BaselineInstaller,
    [Parameter(Mandatory)][string] $CandidateInstaller,
    [Parameter(Mandatory)][string] $BaselineDesktopHash,
    [Parameter(Mandatory)][string] $CandidateDesktopHash
)

$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Installer lifecycle tests require a disposable GitHub-hosted Windows runner.'
}

$baseline = (Resolve-Path -LiteralPath $BaselineInstaller).Path
$candidate = (Resolve-Path -LiteralPath $CandidateInstaller).Path
$installDir = Join-Path $env:LOCALAPPDATA 'ShieldPlus'
$uninstaller = Join-Path $installDir 'uninstall.exe'
$ollamaDir = Join-Path $env:USERPROFILE '.ollama'
$appData = Join-Path $env:LOCALAPPDATA 'org.shieldplus.desktop'
if ((Test-Path -LiteralPath $installDir) -or (Test-Path -LiteralPath $ollamaDir) -or (Test-Path -LiteralPath $appData)) {
    throw 'Expected clean ShieldPlus and Ollama directories.'
}
$modelDir = Join-Path $ollamaDir 'models'
New-Item -ItemType Directory -Path $modelDir -Force | Out-Null
$model = Join-Path $modelDir 'acceptance-sentinel.txt'
Set-Content -LiteralPath $model -Value 'Disposable installer preservation fixture'
$modelHash = (Get-FileHash -LiteralPath $model).Hash
New-Item -ItemType Directory -Path $appData | Out-Null
$profileFixture = Join-Path $appData 'acceptance-sentinel.txt'
Set-Content -LiteralPath $profileFixture -Value 'Disposable ShieldPlus profile fixture'
$profileHash = (Get-FileHash -LiteralPath $profileFixture).Hash

function Invoke-SilentExe([string] $file, [switch] $Setup) {
    $arguments = @('/S')
    if ($Setup) { $arguments += "/D=$installDir" }
    Write-Host "Running $(Split-Path -Leaf $file) in silent mode."
    $process = Start-Process -FilePath $file -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "$(Split-Path -Leaf $file) exited $($process.ExitCode)." }
}

function Assert-DataPreserved {
    if ((Get-FileHash -LiteralPath $model).Hash -ne $modelHash) {
        throw 'Existing Ollama storage fixture changed.'
    }
    if ((Get-FileHash -LiteralPath $profileFixture).Hash -ne $profileHash) {
        throw 'Existing ShieldPlus profile fixture changed.'
    }
}

function Assert-Installed([string] $expectedHash, [string] $version) {
    $desktop = Join-Path $installDir 'shieldplus-desktop.exe'
    if (!(Test-Path -LiteralPath $desktop -PathType Leaf)) {
        $entries = @(Get-ChildItem -LiteralPath $installDir -File -ErrorAction SilentlyContinue).Name -join ', '
        throw "Expected ShieldPlus desktop at the test install destination. Files found: $entries"
    }
    $observedHash = (Get-FileHash -LiteralPath $desktop).Hash
    if ($observedHash -ne $expectedHash) {
        throw "ShieldPlus $version installed SHA-256 $observedHash, expected $expectedHash."
    }
    $registered = Get-ItemPropertyValue -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\ShieldPlus' -Name 'DisplayVersion'
    if ($registered -ne $version) {
        throw "ShieldPlus registered version $registered when $version was expected."
    }
    foreach ($relative in @('uninstall.exe', 'shieldplus-service.exe', 'resources/rules', 'resources/feeds', 'extensions/shieldplus-browser')) {
        if (!(Test-Path -LiteralPath (Join-Path $installDir $relative))) {
            throw "Missing installed component $relative."
        }
    }
    Assert-DataPreserved
}

function Assert-Removed {
    if ((Test-Path -LiteralPath $installDir) -and @(Get-ChildItem -LiteralPath $installDir -Recurse -File).Count) {
        throw 'Installation files remain after uninstall.'
    }
    Assert-DataPreserved
}

try {
    Invoke-SilentExe $baseline -Setup
    Assert-Installed $BaselineDesktopHash '0.1.0-alpha.1'
    Write-Host 'Sprint 7 baseline install verified.'

    Invoke-SilentExe $candidate -Setup
    Assert-Installed $CandidateDesktopHash '0.1.0-alpha.4'
    Write-Host 'In-place candidate upgrade verified.'

    Invoke-SilentExe $uninstaller
    Assert-Removed
    Invoke-SilentExe $baseline -Setup
    Assert-Installed $BaselineDesktopHash '0.1.0-alpha.1'
    Write-Host 'Rollback by uninstalling candidate and reinstalling Sprint 7 verified.'

    Invoke-SilentExe $uninstaller
    Assert-Removed
    Invoke-SilentExe $candidate -Setup
    Assert-Installed $CandidateDesktopHash '0.1.0-alpha.4'
    Write-Host 'Clean candidate install verified.'
    Invoke-SilentExe $uninstaller
    Assert-Removed
    Write-Host 'Candidate uninstall verified. ShieldPlus and Ollama data fixtures preserved throughout.'
}
finally {
    if (Test-Path -LiteralPath $uninstaller -PathType Leaf) {
        Invoke-SilentExe $uninstaller
    }
}
