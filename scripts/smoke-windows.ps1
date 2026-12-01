# Run only on a disposable GitHub Actions Windows runner, never on a user's PC.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or -not $env:RUNNER_TEMP) {
    throw 'Installer smoke checks require a disposable GitHub Actions runner.'
}
if (Get-Process -Name burnrate -ErrorAction SilentlyContinue) {
    throw 'An existing Burnrate process would invalidate this check.'
}
$workspaceRoot = Split-Path -Parent $PSScriptRoot
$smokeRoot = [IO.Path]::GetFullPath((Join-Path $env:RUNNER_TEMP 'burnrate-installer-smoke'))
$runnerRoot = [IO.Path]::GetFullPath($env:RUNNER_TEMP).TrimEnd('\') + '\'
if (-not $smokeRoot.StartsWith($runnerRoot, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Smoke directory must stay inside RUNNER_TEMP.'
}
New-Item -ItemType Directory -Path $smokeRoot -Force | Out-Null

function Run-Installer([string] $File, [string] $Arguments) {
    $process = Start-Process -FilePath $File -ArgumentList $Arguments -WindowStyle Hidden -PassThru
    if (-not $process.WaitForExit(120000)) {
        $process.Kill()
        throw "Installer timed out: $File"
    }
    if ($process.ExitCode -notin @(0, 3010)) {
        throw "Installer failed with exit code $($process.ExitCode): $File"
    }
}

$installer = @(Get-ChildItem -LiteralPath (Join-Path $workspaceRoot 'release-artifacts') -Filter '*-setup.exe')
if ($installer.Count -ne 1) { throw 'Expected one NSIS installer.' }
$installDir = Join-Path $smokeRoot 'Burnrate'
Run-Installer $installer[0].FullName "/S /D=$installDir"
$binary = Join-Path $installDir 'burnrate.exe'
if (-not (Test-Path -LiteralPath $binary)) { throw 'Installed executable is missing.' }
$application = $null
try {
    $application = Start-Process -FilePath $binary -WindowStyle Hidden -PassThru
    if ($application.WaitForExit(10000)) { throw "Application exited early: $($application.ExitCode)" }
} finally {
    if ($application -and -not $application.HasExited) {
        Stop-Process -Id $application.Id -Force
        $application.WaitForExit()
    }
}
# Same-version reinstall; older-version upgrades still require the manual checklist.
$dataDir = Join-Path ([Environment]::GetFolderPath('UserProfile')) '.burnrate'
New-Item -ItemType Directory -Path $dataDir -Force | Out-Null
$stateFile = Join-Path $dataDir 'state.json'
'{"settings":{"theme":"dark"},"tasks":[{"id":"smoke","title":"Keep my task"}]}' | Set-Content -LiteralPath $stateFile
$stateHash = (Get-FileHash -LiteralPath $stateFile).Hash
Run-Installer $installer[0].FullName "/S /D=$installDir"
if ((Get-FileHash -LiteralPath $stateFile).Hash -ne $stateHash) { throw 'Reinstall changed user settings or tasks.' }
Run-Installer (Join-Path $installDir 'uninstall.exe') "/S _?=$installDir"
if (Test-Path -LiteralPath $binary) { throw 'Uninstall left the application executable behind.' }
if ((Get-FileHash -LiteralPath $stateFile).Hash -ne $stateHash) { throw 'Default uninstall should keep user data.' }
Write-Output 'NSIS install, launch, reinstall and uninstall checks passed.'
