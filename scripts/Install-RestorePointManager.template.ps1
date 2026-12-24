<#
.SYNOPSIS
  Installs, updates or repairs Restore Point Manager __VERSION__.

.DESCRIPTION
  Downloads the MSI of the device's architecture from the GitHub release, checks its SHA-256 and installs it silently.
  A device that already has this version is repaired, and version 1 (the PowerShell scripts) is replaced.

  Use it as an Intune platform script (run as SYSTEM, in 64-bit PowerShell or not), as the remediation script of a
  Remediation, or in an elevated prompt. The Win32 app (.intunewin) is the recommended way; this is the alternative for
  who does not use Win32 apps.

  https://github.com/sesantanajr/Intune-RestorePointManager

.PARAMETER Msi
  Path of an MSI that is already on the device or on a file share. Nothing is downloaded, but the SHA-256 is still
  checked.
#>
[CmdletBinding()]
param([string]$Msi)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue' # the progress bar makes the download many times slower

$version = '__VERSION__'
$release = "https://github.com/sesantanajr/Intune-RestorePointManager/releases/download/v$version"
$sha256 = @{
    x64   = '__SHA256_X64__'
    arm64 = '__SHA256_ARM64__'
}

$identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Output 'Run this script as an administrator or as SYSTEM.'
    exit 5
}

# The registry has the architecture of Windows even when PowerShell is emulated.
$processor = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment').PROCESSOR_ARCHITECTURE
$architecture = switch ($processor) { 'AMD64' { 'x64' } 'ARM64' { 'arm64' } }
if (-not $architecture) {
    Write-Output "Restore Point Manager needs 64-bit Windows; this device is $processor."
    exit 1
}

# Standard users cannot write here, so nobody can change the file between the check and the installation.
$programFiles = if ($env:ProgramW6432) { $env:ProgramW6432 } else { $env:ProgramFiles }
$work = Join-Path $programFiles "Jornada365\Setup-$([guid]::NewGuid())"
$log = Join-Path $env:SystemRoot 'Logs\RestorePointManager\Setup.log'
try {
    foreach ($folder in $work, (Split-Path $log)) { $null = New-Item $folder -ItemType Directory -Force }
    $package = Join-Path $work "RestorePointManager-$architecture.msi"
    if ($Msi) {
        Copy-Item -LiteralPath $Msi -Destination $package
    }
    else {
        [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
        $url = "$release/RestorePointManager-$architecture.msi"
        for ($attempt = 1; ; $attempt++) {
            try {
                Invoke-WebRequest $url -OutFile $package -UseBasicParsing
                break
            }
            catch {
                if ($attempt -ge 3) { throw "Downloading $url failed: $($_.Exception.Message)" }
                Start-Sleep -Seconds (15 * $attempt)
            }
        }
    }
    $actual = (Get-FileHash -LiteralPath $package -Algorithm SHA256).Hash
    if ($actual -ne $sha256[$architecture]) {
        throw "The package is not the one of version $version (SHA-256 $actual, expected $($sha256[$architecture]))."
    }

    # 1618: another installation is running.
    for ($attempt = 1; ; $attempt++) {
        $arguments = "/i `"$package`" /qn /norestart /l* `"$log`""
        $code = (Start-Process "$env:SystemRoot\System32\msiexec.exe" $arguments -Wait -PassThru).ExitCode
        if ($code -ne 1618 -or $attempt -ge 10) { break }
        Start-Sleep -Seconds 30
    }
    if ($code -notin 0, 1641, 3010) { throw "Windows Installer returned $code. Log: $log" }
    Write-Output "Restore Point Manager $version installed ($architecture)."
    exit 0
}
catch {
    Write-Output "Restore Point Manager was not installed. $($_.Exception.Message)"
    exit 1
}
finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    # Only when nothing was installed; otherwise the folder is not empty.
    try { [IO.Directory]::Delete((Split-Path $work)) } catch { Write-Verbose $_.Exception.Message }
}
