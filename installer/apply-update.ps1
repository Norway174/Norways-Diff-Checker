$ErrorActionPreference = 'Stop'
$log = Join-Path (Split-Path -LiteralPath $env:NDC_UPDATE_INSTALLER) 'last-error.txt'
try {
    Remove-Item -LiteralPath $log -ErrorAction SilentlyContinue
    $parent = Get-Process -Id ([int]$env:NDC_UPDATE_PARENT) -ErrorAction SilentlyContinue
    if ($parent -and !$parent.WaitForExit(30000)) {
        throw 'The app did not close. Close it and try again.'
    }
    $env:NDC_UPDATE_ERROR_LOG = $log
    $process = Start-Process -FilePath $env:NDC_UPDATE_INSTALLER -ArgumentList '/S', '/UPDATE', '/NOLAUNCH' -PassThru -Wait
    $installed = Get-ItemProperty -LiteralPath 'HKCU:\Software\NorwaysDiffChecker'
    if ($process.ExitCode -ne 0 -or $installed.InstalledCommit -ine $env:NDC_UPDATE_COMMIT) {
        $details = if (Test-Path -LiteralPath $log -PathType Leaf) { Get-Content -LiteralPath $log -Raw }
        throw "The installer did not complete the update (exit code $($process.ExitCode)). $details`nTry running the installer from GitHub Releases manually."
    }
    Remove-Item Env:\NDC_UPDATE_ERROR_LOG
    if ($env:NDC_UPDATE_REOPEN -eq '1') {
        Start-Process -FilePath (Join-Path $installed.AppPath 'norways-diff-checker.exe')
    }
} catch {
    $message = $_.Exception.Message
    try { Set-Content -LiteralPath $log -Value $message -Encoding UTF8 } catch {}
    Add-Type -AssemblyName System.Windows.Forms
    [void][System.Windows.Forms.MessageBox]::Show($message, 'Norways Diff Checker - Update failed', 'OK', 'Error')
    exit 1
}
