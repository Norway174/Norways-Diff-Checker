param(
    [Parameter(Mandatory)][string]$InstallDir,
    [Parameter(Mandatory)][string]$SourceExe,
    [Parameter(Mandatory)][string]$SelfInstaller
)
$ErrorActionPreference = 'Stop'
trap {
    if ($env:NDC_UPDATE_ERROR_LOG) {
        Set-Content -LiteralPath $env:NDC_UPDATE_ERROR_LOG -Value $_.Exception.Message -Encoding UTF8 -ErrorAction SilentlyContinue
    }
    Write-Error -ErrorRecord $_ -ErrorAction Continue
    exit 1
}

$destination = [IO.Path]::GetFullPath($InstallDir)
if ([IO.Path]::GetPathRoot($destination).TrimEnd('\') -eq $destination.TrimEnd('\')) {
    throw 'The install folder cannot be a drive root.'
}
$installedExe = Join-Path $destination 'norways-diff-checker.exe'
$installedInstaller = Join-Path $destination 'Installer.exe'

$deadline = [DateTime]::UtcNow.AddSeconds(30)
while (Get-Process -Name 'norways-diff-checker' -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $installedExe }) {
    if ([DateTime]::UtcNow -ge $deadline) { throw 'Close Norways Diff Checker and run the installer again.' }
    Start-Sleep -Milliseconds 500
}

New-Item -ItemType Directory -Path $destination -Force | Out-Null
$files = @(@{ Source = $SourceExe; Target = $installedExe })
if (![string]::Equals([IO.Path]::GetFullPath($SelfInstaller), $installedInstaller, [StringComparison]::OrdinalIgnoreCase)) {
    $files += @{ Source = $SelfInstaller; Target = $installedInstaller }
}
foreach ($file in $files) {
    $suffix = [Guid]::NewGuid().ToString('N')
    $file.Stage = Join-Path $destination ('.ndc-stage-' + $suffix)
    $file.Backup = Join-Path $destination ('.ndc-backup-' + $suffix)
    $file.Committed = $false
}

try {
    foreach ($file in $files) { [IO.File]::Copy($file.Source, $file.Stage) }
    foreach ($file in $files) {
        if ([IO.File]::Exists($file.Target)) {
            [IO.File]::Replace($file.Stage, $file.Target, $file.Backup)
        } else {
            [IO.File]::Move($file.Stage, $file.Target)
        }
        $file.Committed = $true
    }
} catch {
    $failure = $_
    for ($index = $files.Count - 1; $index -ge 0; $index--) {
        $file = $files[$index]
        if (!$file.Committed) { continue }
        try {
            if ([IO.File]::Exists($file.Backup)) {
                [IO.File]::Replace($file.Backup, $file.Target, [NullString]::Value)
            } else {
                [IO.File]::Delete($file.Target)
            }
        } catch {
            Write-Warning "Could not restore $($file.Target). Any backup is at $($file.Backup)."
        }
    }
    throw $failure
} finally {
    foreach ($file in $files) {
        Remove-Item -LiteralPath $file.Stage -ErrorAction SilentlyContinue
    }
}
foreach ($file in $files) {
    Remove-Item -LiteralPath $file.Backup -ErrorAction SilentlyContinue
}
