#Requires -Version 5.1
<#
.SYNOPSIS
    Removes the Restore Point Manager engine (scheduled task, files, state and event source).

.DESCRIPTION
    Restore points already created are kept: they belong to Windows System Restore and can be removed in
    System Properties > System Protection > Configure > Delete. The policy key
    HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager is not touched: it is managed by Intune or
    Group Policy (remove the assignment of the profile instead).
    Run as SYSTEM in 64-bit PowerShell. Exit 0 = removed (or not present), 1 = failure.

.NOTES
    https://github.com/sesantanajr/Intune-RestorePointManager - MIT License - Jornada 365
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'

if ([Environment]::Is64BitOperatingSystem -and -not [Environment]::Is64BitProcess) {
    $native = Join-Path $env:SystemRoot 'Sysnative\WindowsPowerShell\v1.0\powershell.exe'
    & $native -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $PSCommandPath
    exit $LASTEXITCODE
}

$Root = Join-Path $env:ProgramData 'Jornada365\RestorePointManager'
$ProductKey = 'HKLM:\SOFTWARE\Jornada365\RestorePointManager'

try {
    $task = Get-ScheduledTask -TaskPath '\Jornada365\' -TaskName 'RestorePointManager' -ErrorAction SilentlyContinue
    if ($null -ne $task) {
        Stop-ScheduledTask -TaskPath '\Jornada365\' -TaskName 'RestorePointManager' -ErrorAction SilentlyContinue
        Unregister-ScheduledTask -TaskPath '\Jornada365\' -TaskName 'RestorePointManager' -Confirm:$false
        Write-Output 'Scheduled task removed.'
    }
    if (Test-Path -LiteralPath $Root) {
        Remove-Item -LiteralPath $Root -Recurse -Force
        Write-Output "$Root removed."
    }
    $parent = Join-Path $env:ProgramData 'Jornada365'
    if ((Test-Path -LiteralPath $parent) -and @(Get-ChildItem -LiteralPath $parent -Force).Count -eq 0) {
        Remove-Item -LiteralPath $parent -Force
    }
    if (Test-Path -LiteralPath $ProductKey) {
        Remove-Item -LiteralPath $ProductKey -Recurse -Force
        Write-Output "$ProductKey removed."
    }
    $parentKey = 'HKLM:\SOFTWARE\Jornada365'
    if ((Test-Path -LiteralPath $parentKey) -and @(Get-ChildItem -LiteralPath $parentKey).Count -eq 0 -and
        @((Get-Item -LiteralPath $parentKey).Property).Count -eq 0) {
        Remove-Item -LiteralPath $parentKey -Force
    }
    if ([Diagnostics.EventLog]::SourceExists('RestorePointManager')) {
        Remove-EventLog -Source 'RestorePointManager'
        Write-Output 'Event source removed.'
    }
    Write-Output 'Restore Point Manager removed. Existing restore points were kept.'
    exit 0
}
catch {
    Write-Output ('Uninstall failed: {0}' -f $_.Exception.Message)
    exit 1
}
