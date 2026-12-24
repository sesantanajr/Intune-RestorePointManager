<#
.SYNOPSIS
  Removes Restore Point Manager 2.0 or later, whatever the version and the architecture.

.DESCRIPTION
  Removes the application, its scheduled task, its log and its saved state. Restore points already created are kept;
  they belong to Windows. The policies are kept too: remove their assignment in Intune or Group Policy.

  Run it as SYSTEM (Intune platform script or Remediation) or in an elevated prompt.

  https://github.com/sesantanajr/Intune-RestorePointManager
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$upgradeCode = '{A5425F96-739D-4241-AF30-858C021389C3}' # the same in every version

$identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Output 'Run this script as an administrator or as SYSTEM.'
    exit 5
}

$installer = New-Object -ComObject WindowsInstaller.Installer
$products = @($installer.RelatedProducts($upgradeCode))
if (-not $products) {
    Write-Output 'Restore Point Manager is not installed.'
    exit 0
}
foreach ($product in $products) {
    # 1618: another installation is running.
    for ($attempt = 1; ; $attempt++) {
        $code = (Start-Process "$env:SystemRoot\System32\msiexec.exe" "/x $product /qn /norestart" -Wait -PassThru).ExitCode
        if ($code -ne 1618 -or $attempt -ge 10) { break }
        Start-Sleep -Seconds 30
    }
    if ($code -notin 0, 1605, 1641, 3010) {
        Write-Output "Windows Installer returned $code while removing $product."
        exit 1
    }
}
Write-Output 'Restore Point Manager was removed.'
exit 0
