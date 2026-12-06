param(
    [Parameter(Mandatory)][string] $BaselineInstaller,
    [Parameter(Mandatory)][string] $CandidateInstaller,
    [Parameter(Mandatory)][string] $BaselineDesktopHash,
    [Parameter(Mandatory)][string] $CandidateDesktopHash,
    [Parameter(Mandatory)][string] $CandidateVersion
)

$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Installer lifecycle tests require a disposable GitHub-hosted Windows runner.'
}

$baseline = (Resolve-Path -LiteralPath $BaselineInstaller).Path
$candidate = (Resolve-Path -LiteralPath $CandidateInstaller).Path
$installDir = Join-Path $env:LOCALAPPDATA 'ShieldPlus'
$uninstaller = Join-Path $installDir 'uninstall.exe'
$serviceExe = Join-Path $installDir 'shieldplus-service.exe'
$database = Join-Path $installDir 'shieldplus.db'
$baselineVersion = '0.1.0-alpha.7'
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

function Invoke-SilentExe([string] $file, [switch] $Setup, [int] $ExpectedExit = 0) {
    $arguments = @('/S')
    if ($Setup) { $arguments += "/D=$installDir" }
    elseif ($ExpectedExit) {
        # A refusal leaves the uninstaller in place. Run it directly to capture its exit code.
        $arguments += "_?=$installDir"
    }
    Write-Host "Running $(Split-Path -Leaf $file) in silent mode."
    $process = Start-Process -FilePath $file -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne $ExpectedExit) {
        throw "$(Split-Path -Leaf $file) exited $($process.ExitCode), expected $ExpectedExit."
    }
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
    foreach ($relative in @('uninstall.exe', 'shieldplus-desktop.exe', 'shieldplus-service.exe', 'resources/rules/manifest.json', 'resources/feeds/manifest.json', 'extensions/shieldplus-browser/manifest.json')) {
        if (Test-Path -LiteralPath (Join-Path $installDir $relative)) {
            throw "Installed component $relative remains after uninstall."
        }
    }
    Assert-DataPreserved
}

function Start-TestSidecar([string] $version) {
    $sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    $pipe = "ShieldPlusUser-$sid-v$($version -replace '[^A-Za-z0-9-]', '_')"
    $process = Start-Process -FilePath $serviceExe -ArgumentList '--local-session' -WindowStyle Hidden -PassThru
    $deadline = [DateTime]::UtcNow.AddSeconds(30)
    try {
        while ([DateTime]::UtcNow -lt $deadline -and !$process.HasExited) {
            $client = [IO.Pipes.NamedPipeClientStream]::new('.', $pipe, [IO.Pipes.PipeDirection]::InOut)
            try {
                $client.Connect(250)
                Write-Host "ShieldPlus $version sidecar accepted a connection."
                return $process
            }
            catch [TimeoutException] {}
            finally { $client.Dispose() }
        }
        throw "ShieldPlus $version sidecar did not start."
    }
    catch {
        Stop-TestSidecar $process
        throw
    }
}

function Stop-TestSidecar([Diagnostics.Process] $process) {
    if ($process -and !$process.HasExited) {
        $process.Kill()
        if (!$process.WaitForExit(10000)) { throw 'Test sidecar did not stop.' }
    }
}

try {
    Invoke-SilentExe $baseline -Setup
    Assert-Installed $BaselineDesktopHash $baselineVersion
    $service = Start-TestSidecar $baselineVersion
    $baselineServiceHash = (Get-FileHash -LiteralPath $serviceExe).Hash
    Invoke-SilentExe $candidate -Setup -ExpectedExit 3
    if ($service.HasExited -or (Get-FileHash -LiteralPath $serviceExe).Hash -ne $baselineServiceHash) {
        throw 'Rejected upgrade stopped or replaced the baseline sidecar.'
    }
    Assert-Installed $BaselineDesktopHash $baselineVersion
    Stop-TestSidecar $service
    $databaseHash = (Get-FileHash -LiteralPath $database).Hash

    Invoke-SilentExe $candidate -Setup
    Assert-Installed $CandidateDesktopHash $CandidateVersion
    if ((Get-FileHash -LiteralPath $database).Hash -ne $databaseHash) {
        throw 'Upgrade changed the existing database before service startup.'
    }
    $service = Start-TestSidecar $CandidateVersion
    Invoke-SilentExe $uninstaller -ExpectedExit 3
    if ($service.HasExited) { throw 'Rejected uninstall stopped the candidate sidecar.' }
    Assert-Installed $CandidateDesktopHash $CandidateVersion
    Stop-TestSidecar $service
    $databaseHash = (Get-FileHash -LiteralPath $database).Hash
    Write-Host 'Candidate upgrade and live-service removal guard verified.'

    Invoke-SilentExe $uninstaller
    Assert-Removed
    Invoke-SilentExe $baseline -Setup
    Assert-Installed $BaselineDesktopHash $baselineVersion
    if ((Get-FileHash -LiteralPath $database).Hash -ne $databaseHash) {
        throw 'Uninstall or rollback changed the existing database.'
    }
    $service = Start-TestSidecar $baselineVersion
    Stop-TestSidecar $service
    Write-Host 'Rollback to alpha.7 and database preservation verified.'

    Invoke-SilentExe $uninstaller
    Assert-Removed
    Invoke-SilentExe $candidate -Setup
    Assert-Installed $CandidateDesktopHash $CandidateVersion
    Write-Host 'Clean candidate install verified.'
    Invoke-SilentExe $uninstaller
    Assert-Removed
    Write-Host 'Candidate uninstall verified. ShieldPlus and Ollama data fixtures preserved throughout.'
}
finally {
    Stop-TestSidecar $service
    if (Test-Path -LiteralPath $uninstaller -PathType Leaf) {
        Invoke-SilentExe $uninstaller
    }
}
