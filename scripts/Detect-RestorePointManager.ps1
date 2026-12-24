<#
.SYNOPSIS
  Says whether Restore Point Manager is installed, up to date and working.

.DESCRIPTION
  One line of text and an exit code: 0 = everything is fine, 1 = the device needs attention.

  Use it as the detection script of an Intune Remediation. With Install-RestorePointManager.ps1 as the remediation
  script, the Remediation also installs, updates and repairs the application. The line of text is the column
  "Pre-remediation detection output" of the device status report.

  https://github.com/sesantanajr/Intune-RestorePointManager
#>
[CmdletBinding()]
param()

# Devices with an older version, version 1 included, are reported as not up to date.
$minimumVersion = [version]'2.0.0'

$programFiles = if ($env:ProgramW6432) { $env:ProgramW6432 } else { $env:ProgramFiles }
$program = Join-Path $programFiles 'Jornada365\RestorePointManager\RestorePointManager.exe'
if (-not (Test-Path -LiteralPath $program)) {
    Write-Output 'Not installed'
    exit 1
}
$version = [version](Get-Item -LiteralPath $program).VersionInfo.ProductVersion
if ($version -lt $minimumVersion) {
    Write-Output "Not up to date: version $version, expected $minimumVersion or later"
    exit 1
}
# The program writes UTF-8. Without a console, as in some management agents, there is nothing to configure.
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch { Write-Verbose 'No console.' }
& $program detect
exit $LASTEXITCODE
