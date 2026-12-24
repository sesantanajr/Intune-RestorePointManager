<#
.SYNOPSIS
  Installs the real packages on a real Windows and checks what they do. It changes the device: use a disposable one.

.DESCRIPTION
  Runs in an elevated PowerShell 7, after tools/build-packages.ps1. On Windows Server, which has no System Restore, it
  only checks the installation, the scheduled task and the reports. On Windows 10 and 11 it also creates, limits and
  deletes restore points.

  -PreviousVersion is the install script of version 1.0 and -NextPackages a folder with packages of version 99.0.0. They
  are used to test upgrades.
#>
[CmdletBinding()]
param(
    [string]$Packages = (Join-Path (Split-Path $PSScriptRoot) 'out'),
    [string]$PreviousVersion,
    [string]$NextPackages
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$architecture = if ([Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq 'Arm64') { 'arm64' } else { 'x64' }
$msi = Join-Path $Packages "RestorePointManager-$architecture.msi"
$isClient = (Get-CimInstance Win32_OperatingSystem).ProductType -eq 1
$allowServer = if ($isClient) { '' } else { 'ALLOWSERVER=1' }

$folder = "$env:ProgramFiles\Jornada365\RestorePointManager"
$exe = "$folder\RestorePointManager.exe"
$logs = "$env:SystemRoot\Logs\RestorePointManager"
$policyKey = 'HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager'
$stateKey = 'HKLM:\SOFTWARE\Jornada365\RestorePointManager\State'
$sourceKey = 'HKLM:\SYSTEM\CurrentControlSet\Services\EventLog\Application\RestorePointManager'
$restoreKey = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore'
$task = @{ TaskPath = '\Jornada365\'; TaskName = 'Restore Point Manager' }
$started = Get-Date
$failed = 0
$savedLog = ''
$report = [Collections.Generic.List[string]]::new()

function Write-Result {
    param([string]$Text)
    $report.Add($Text)
    Write-Host $Text
}

function Test {
    param([string]$Name, [scriptblock]$Body)
    $watch = [Diagnostics.Stopwatch]::StartNew()
    try {
        & $Body
        Write-Result ('PASS  {0} ({1:n1} s)' -f $Name, $watch.Elapsed.TotalSeconds)
    }
    catch {
        $script:failed++
        $text = "$($_.Exception.Message) ($($_.ScriptStackTrace -split "`n" | Select-Object -First 3 | Out-String))"
        Write-Result "FAIL  ${Name}: $text"
        Write-Host "::error title=${Name}::$($text -replace '\r?\n', '%0A')"
    }
}

function Assert {
    param($Condition, [string]$Message)
    if (-not $Condition) { throw $Message }
}

function Assert-Equal {
    param($Actual, $Expected, [string]$What)
    if ("$Actual" -cne "$Expected") { throw "${What}: expected '$Expected', found '$Actual'" }
}

function Get-Value {
    param([string]$Key, [string]$Name)
    if (Test-Path $Key) { (Get-Item $Key).GetValue($Name) }
}

function Set-Policy {
    param([hashtable]$Values)
    if (-not (Test-Path $policyKey)) { [void](New-Item $policyKey -Force) }
    foreach ($name in $Values.Keys) {
        $value = $Values[$name]
        if ($null -eq $value) { Remove-ItemProperty $policyKey $name -ErrorAction Ignore }
        else { Set-ItemProperty $policyKey $name $value -Type $(if ($value -is [string]) { 'String' } else { 'DWord' }) }
    }
}

function Wait-Until {
    param([scriptblock]$Condition, [int]$Seconds, [string]$What)
    $limit = (Get-Date).AddSeconds($Seconds)
    while (-not (& $Condition)) {
        if ((Get-Date) -gt $limit) { throw "Waited $Seconds seconds for: $What" }
        Start-Sleep -Milliseconds 500
    }
}

<# Runs the scheduled task from start to end, as SYSTEM. Runs that its own triggers start are waited for. #>
function Invoke-Engine {
    param([int]$Seconds = 600)
    Wait-Until { (Get-ScheduledTask @task).State -ne 'Running' } $Seconds 'the previous run'
    $before = Get-Date
    Start-ScheduledTask @task
    Wait-Until { (Get-Value $stateKey 'LastRun') -and [datetime](Get-Value $stateKey 'LastRun') -ge $before.AddSeconds(-1) } 60 'the engine to start'
    Wait-Until { (Get-ScheduledTask @task).State -ne 'Running' } $Seconds 'the engine to finish'
    $code = (Get-ScheduledTask @task | Get-ScheduledTaskInfo).LastTaskResult
    Assert ($code -eq 0) "The engine ended with $code. $(Get-Value $stateKey 'LastMessage')"
}

function Invoke-Msi {
    param([string]$Arguments, [int[]]$Expected = 0)
    $log = "$env:TEMP\msi-$([guid]::NewGuid()).log"
    $code = (Start-Process msiexec.exe "$Arguments /qn /norestart /l* `"$log`"" -Wait -PassThru).ExitCode
    if ($code -notin $Expected) {
        $tail = (Get-Content $log | Where-Object { $_ -match 'WixQuietExec|error|Return value 3|LaunchCondition' } | Select-Object -Last 25) -join "`n"
        throw "msiexec $Arguments returned $code`n$tail"
    }
}

function Get-InstalledProduct {
    Get-ChildItem 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall' |
        Where-Object { $_.GetValue('DisplayName') -eq 'Restore Point Manager' }
}

function Get-RestorePoint { Get-CimInstance -Namespace root/default -ClassName SystemRestore | Sort-Object SequenceNumber }

function Get-RestorePointText { (Get-RestorePoint | ForEach-Object { "$($_.SequenceNumber) $($_.Description)" }) -join '; ' }

function Get-EngineEvent {
    param([int]$Id)
    Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'RestorePointManager'; Id = $Id; StartTime = $started } -MaxEvents 1 -ErrorAction Ignore
}

function Get-StorageLimit {
    $volume = Get-CimInstance Win32_Volume -Filter "DriveLetter='$env:SystemDrive'"
    $storage = Get-CimInstance Win32_ShadowStorage | Where-Object { $_.Volume.DeviceID -eq $volume.DeviceID }
    if ($storage) { [math]::Round($storage.MaxSpace * 100 / $volume.Capacity) }
}

$os = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
Write-Result "Windows build $($os.CurrentBuildNumber).$($os.UBR), $($os.EditionID), $($os.InstallationType), $architecture"

# ---------------------------------------------------------------------------------------------------------------------

Test 'the .intunewin has the same MSI inside' {
    Add-Type -AssemblyName System.IO.Compression
    $file = [IO.Compression.ZipFile]::OpenRead([IO.Path]::ChangeExtension($msi, 'intunewin'))
    try {
        $read = {
            param($name)
            $stream = $file.GetEntry("IntuneWinPackage/$name").Open(); $memory = [IO.MemoryStream]::new()
            $stream.CopyTo($memory); $stream.Dispose(); , $memory.ToArray()
        }
        $info = ([xml][Text.Encoding]::UTF8.GetString((& $read 'Metadata/Detection.xml'))).ApplicationInfo
        [byte[]]$bytes = & $read 'Contents/IntunePackage.intunewin'
    }
    finally { $file.Dispose() }
    $keys = $info.EncryptionInfo
    $hmac = [Security.Cryptography.HMACSHA256]::new([Convert]::FromBase64String($keys.MacKey))
    $mac = [Convert]::ToBase64String($hmac.ComputeHash($bytes, 32, $bytes.Length - 32))
    Assert-Equal $mac $keys.Mac 'HMAC'
    Assert-Equal ([Convert]::ToBase64String($bytes, 0, 32)) $keys.Mac 'HMAC at the start of the file'
    Assert-Equal ([Convert]::ToBase64String($bytes, 32, 16)) $keys.InitializationVector 'Initialization vector'
    $aes = [Security.Cryptography.Aes]::Create()
    $aes.Key = [Convert]::FromBase64String($keys.EncryptionKey)
    $aes.IV = [Convert]::FromBase64String($keys.InitializationVector)
    [byte[]]$plain = $aes.CreateDecryptor().TransformFinalBlock($bytes, 48, $bytes.Length - 48)
    Assert-Equal $plain.Length $info.UnencryptedContentSize 'Size'
    Assert-Equal ([Convert]::ToBase64String([Security.Cryptography.SHA256]::HashData($plain))) $keys.FileDigest 'Digest'
    $inner = [IO.Compression.ZipArchive]::new([IO.MemoryStream]::new($plain))
    Assert-Equal (($inner.Entries | ForEach-Object FullName) -join ',') $info.SetupFile 'Files inside'
    $hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($inner.Entries[0].Open()))
    Assert-Equal $hash (Get-FileHash $msi).Hash 'MSI inside'
}

if (-not $isClient) {
    Test 'Windows Server is refused' {
        Invoke-Msi "/i `"$msi`"" 1603
        Assert (-not (Test-Path $exe)) 'The program was installed anyway.'
    }
}

if ($PreviousVersion) {
    Test 'version 1 is installed and used' {
        Set-Policy @{ Enabled = 1; EnsureSystemProtection = 1; MaxStoragePercent = 5; NameTemplate = 'V1 {DATE} {TIME}'; TimeFormat = 'HH:mm:ss' }
        powershell.exe -NoProfile -ExecutionPolicy Bypass -File $PreviousVersion | Out-Host
        Assert-Equal $LASTEXITCODE 0 'Exit code of the version 1 installer'
        Assert (Test-Path "$env:ProgramData\Jornada365\RestorePointManager") 'Version 1 has no files.'
        Wait-Until { (Get-ScheduledTask -TaskPath '\Jornada365\' -TaskName RestorePointManager).State -ne 'Running' } 900 'version 1 to finish'
        if ($isClient) {
            $script:v1Sequences = @(Get-Value $stateKey 'OwnedSequences')
            Assert ($v1Sequences.Count -eq 1) "Version 1 created $($v1Sequences.Count) restore points: $(Get-Value $stateKey 'LastMessage')"
        }
    }
    Test 'cost of one check of version 1 (nothing due)' {
        $engine = "$env:ProgramData\Jornada365\RestorePointManager\RestorePointManager.ps1"
        $times = foreach ($n in 1..5) { (Measure-Command { powershell.exe -NoProfile -ExecutionPolicy Bypass -File $engine }).TotalMilliseconds }
        Write-Result ('      version 1: {0:n0} ms' -f ($times | Sort-Object)[2])
    }
}

Test 'installation' {
    Set-Policy @{ Enabled = 1; EnsureSystemProtection = 1; MaxStoragePercent = 6; NameTemplate = $null; TimeFormat = 'HH:mm:ss' }
    $watch = [Diagnostics.Stopwatch]::StartNew()
    Invoke-Msi "/i `"$msi`" $allowServer"
    Write-Result ('      installed in {0:n1} s' -f $watch.Elapsed.TotalSeconds)
    foreach ($name in 'RestorePointManager.exe', 'LICENSE.txt', 'THIRD-PARTY-NOTICES.txt') { Assert (Test-Path "$folder\$name") "$name is missing." }
    Assert-Equal @(Get-InstalledProduct).Count 1 'Entries in the installed apps'
    Assert (Get-Value $sourceKey 'EventMessageFile') 'The event source is not registered.'
}

Test 'the scheduled task runs the program as SYSTEM' {
    $definition = Get-ScheduledTask @task
    Assert-Equal $definition.Actions[0].Execute "`"$exe`"" 'Program'
    Assert-Equal $definition.Actions[0].Arguments 'run' 'Arguments'
    Assert ($definition.Principal.UserId -in 'SYSTEM', 'S-1-5-18') "User $($definition.Principal.UserId)"
    Assert-Equal $definition.Settings.DisallowStartIfOnBatteries $false 'DisallowStartIfOnBatteries'
}

Test 'only administrators can change the program and its log' {
    $write = [Security.AccessControl.FileSystemRights]'WriteData, AppendData, Delete, DeleteSubdirectoriesAndFiles, ChangePermissions, TakeOwnership'
    foreach ($path in $folder, $exe, (Split-Path $folder), $logs) {
        foreach ($rule in (Get-Acl $path).GetAccessRules($true, $true, [Security.Principal.SecurityIdentifier])) {
            # Users, Everyone, Authenticated Users, INTERACTIVE
            $everybody = $rule.IdentityReference.Value -in 'S-1-5-32-545', 'S-1-1-0', 'S-1-5-11', 'S-1-5-4'
            $risky = $everybody -and $rule.AccessControlType -eq 'Allow' -and ($rule.FileSystemRights -band $write)
            Assert (-not $risky) "$($rule.IdentityReference) can change ${path}: $($rule.FileSystemRights)"
        }
    }
}

if ($PreviousVersion) {
    Test 'version 1 is gone' {
        Assert (-not (Get-ScheduledTask -TaskPath '\Jornada365\' -TaskName RestorePointManager -ErrorAction Ignore)) 'Its task is still there.'
        Assert (-not (Test-Path "$env:ProgramData\Jornada365")) 'Its files are still there.'
    }
}

Test 'the first run happens by itself' {
    Wait-Until { (Get-Value $stateKey 'EngineVersion') -eq (Get-Item $exe).VersionInfo.ProductVersion } 60 'the first run'
    Wait-Until { (Get-ScheduledTask @task).State -ne 'Running' } 600 'the first run to finish'
}

if (-not $isClient) {
    Test 'on Windows Server the engine says why it does nothing' {
        Assert-Equal (Get-Value $stateKey 'LastResult') 'NotSupported' 'Result'
        Assert ((Get-EngineEvent 1005).Message -match 'Windows Server') "Event text: $((Get-EngineEvent 1005).Message)"
    }
}
else {
    if ($PreviousVersion) {
        Test 'restore points of version 1 are adopted' {
            $owned = @(Get-Value $stateKey 'OwnedRestorePoints')
            Assert ($owned[0] -match "^$($v1Sequences[0])\|.*V1 ") "Owned: $($owned -join '; ')"
            Assert ($null -eq (Get-Value $stateKey 'OwnedSequences')) 'The old list is still there.'
        }
        Test 'the schedule continues from version 1' {
            Assert-Equal @(Get-RestorePoint).Count 1 "Restore points ($(Get-RestorePointText))"
        }
    }

    Test 'a restore point is created on demand, once' {
        Set-Policy @{ OnDemandId = 'CHG-1042'; NameTemplate = 'Teste {DATE} {TIME} {BUILD} ação' }
        Invoke-Engine
        Assert-Equal (Get-Value $stateKey 'LastResult') 'Created' "Result ($(Get-Value $stateKey 'LastMessage'))"
        $point = @(Get-RestorePoint)[-1]
        Assert ($point.Description -match '^Teste \d{4}-\d\d-\d\d \d\d:\d\d:\d\d \d{5}\.\d+ ação \[CHG-1042\]$') "Name: $($point.Description)"
        Assert-Equal $point.RestorePointType 12 'Type'
        Assert-Equal (Get-Value $stateKey 'LastCreatedName') $point.Description 'LastCreatedName'
        $count = @(Get-RestorePoint).Count
        Invoke-Engine
        Assert-Equal @(Get-RestorePoint).Count $count "Restore points after a second run ($(Get-RestorePointText))"
    }
    Test 'the event has the whole text' {
        $created = Get-EngineEvent 1000
        Assert ($created.Message -match 'Restore point "Teste .* ação \[CHG-1042\]" created') "Event text: $($created.Message)"
    }
    Test 'the 24-hour limit of Windows is back as it was' {
        Assert ($null -eq (Get-Value $restoreKey 'SystemRestorePointCreationFrequency')) 'The value is still there.'
        Assert ($null -eq (Get-Value $stateKey 'SavedCreationFrequency')) 'The journal is still there.'
        Set-ItemProperty $restoreKey SystemRestorePointCreationFrequency 1440 -Type DWord
        & $exe create --name 'Limit 1440' | Out-Host
        Assert-Equal $LASTEXITCODE 0 'Exit code'
        Assert-Equal (Get-Value $restoreKey 'SystemRestorePointCreationFrequency') 1440 'Limit'
        Remove-ItemProperty $restoreKey SystemRestorePointCreationFrequency
    }
    Test 'an interrupted creation is repaired' {
        Set-ItemProperty $restoreKey SystemRestorePointCreationFrequency 0 -Type DWord
        Set-ItemProperty $stateKey SavedCreationFrequency 'none'
        Invoke-Engine
        Assert ($null -eq (Get-Value $restoreKey 'SystemRestorePointCreationFrequency')) 'The limit was not restored.'
    }
    Test 'System Protection is on and the storage is limited' {
        Assert-Equal (Get-StorageLimit) 6 'Storage limit (%)'
        Set-Policy @{ MaxStoragePercent = 8 }
        Invoke-Engine
        Assert-Equal (Get-StorageLimit) 8 'Storage limit after changing the policy (%)'
    }
    Test 'System Protection is turned on again when someone turns it off' {
        powershell.exe -NoProfile -Command "Disable-ComputerRestore -Drive '$env:SystemDrive\'" | Out-Host
        Set-Policy @{ OnDemandId = 'CHG-1043'; EnsureSystemProtection = 0 }
        Wait-Until { (Get-ScheduledTask @task).State -ne 'Running' } 600 'the previous run'
        Start-ScheduledTask @task
        Wait-Until { (Get-Value $stateKey 'LastResult') -eq 'Failed' } 120 'the failure without the policy'
        Assert ((Get-Value $stateKey 'LastMessage') -match 'SystemProtectionOff') "Message: $(Get-Value $stateKey 'LastMessage')"
        Assert-Equal (Get-Value $stateKey 'Health') 'Failing' 'Health'
        & $exe detect | Out-Host
        Assert-Equal $LASTEXITCODE 1 'Exit code of detect'
        Set-Policy @{ EnsureSystemProtection = 1 }
        Invoke-Engine
        Assert-Equal (Get-Value $stateKey 'LastResult') 'Created' "Result ($(Get-Value $stateKey 'LastMessage'))"
        Assert ((Get-EngineEvent 1004).Message -match 'was turned on') 'No event 1004.'
        & $exe detect | Out-Host
        Assert-Equal $LASTEXITCODE 0 'Exit code of detect'
    }
    Test 'only our oldest restore points are deleted' {
        Set-ItemProperty $restoreKey SystemRestorePointCreationFrequency 0 -Type DWord
        powershell.exe -NoProfile -Command "Checkpoint-Computer -Description 'Someone else' -RestorePointType APPLICATION_INSTALL" | Out-Host
        Remove-ItemProperty $restoreKey SystemRestorePointCreationFrequency
        Set-Policy @{ MaxRestorePoints = 2 }
        foreach ($name in 'Middle', 'Newest') {
            & $exe create --name $name | Out-Host
            Assert-Equal $LASTEXITCODE 0 'Exit code'
        }
        $points = @(Get-RestorePoint)
        Assert ($points.Description -contains 'Someone else') 'A restore point of another program was deleted.'
        $owned = @(Get-Value $stateKey 'OwnedRestorePoints')
        Assert-Equal $owned.Count 2 'Our restore points'
        Assert-Equal $points.Count 3 "Restore points ($(Get-RestorePointText))"
        Assert (Get-EngineEvent 1002) 'No event 1002.'
        Set-Policy @{ MaxRestorePoints = $null }
    }
    Test 'list and status show the restore points' {
        [Console]::OutputEncoding = [Text.Encoding]::UTF8
        $list = & $exe list --json | ConvertFrom-Json
        Assert-Equal ($list | Where-Object createdHere).Count 2 'Created here'
        Assert-Equal ($list | Where-Object name -eq 'Someone else').createdHere $false 'Of someone else'
        $status = & $exe status --json | ConvertFrom-Json
        Assert-Equal $status.lastRestorePoint.name 'Newest' 'Last restore point'
        Assert-Equal $status.health 'Healthy' 'Health'
        & $exe list | Out-Host
        & $exe status | Out-Host
    }
    Test 'the restore point is created exactly on time' {
        Wait-Until { (Get-ScheduledTask @task).State -ne 'Running' } 600 'the previous run'
        $due = (Get-Date).AddMinutes(2); $due = $due.Date.AddHours($due.Hour).AddMinutes($due.Minute)
        Set-Policy @{ Frequency = 2; TimeOfDay = $due.ToString('HH:mm') }
        Invoke-Engine
        $created = [datetime](Get-Value $stateKey 'LastCreatedTime')
        $late = ($created - $due).TotalSeconds
        Assert ($late -ge 0 -and $late -lt 30) "Due $due, created $created"
        Write-Result ('      {0:n1} s after the scheduled time' -f $late)
    }
    Test 'the Windows policy that turns System Restore off is respected' {
        $key = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\SystemRestore'
        [void](New-Item $key -Force); Set-ItemProperty $key DisableSR 1 -Type DWord
        try {
            Invoke-Engine
            Assert-Equal (Get-Value $stateKey 'LastResult') 'DisabledByWindowsPolicy' 'Result'
        }
        finally { Remove-Item $key -Recurse }
        Invoke-Engine
    }
}

Test 'diagnose' {
    $checks = & $exe diagnose --json | ConvertFrom-Json
    & $exe diagnose | Out-Host
    $problems = @($checks | Where-Object status -eq 'FAIL')
    if ($isClient) { Assert (-not $problems) ($problems | Out-String) }
    else { Assert ($problems.check -contains 'Windows') 'Windows Server was not reported.' }
}

Test 'cost of one check (nothing due)' {
    [void](& $exe run)
    $times = foreach ($n in 1..15) { (Measure-Command { & $exe run }).TotalMilliseconds }
    Write-Result ('      {0:n0} ms' -f ($times | Sort-Object)[7])
}

Test 'a planted link never makes SYSTEM delete the files of someone else' {
    $victim = New-Item "$env:SystemDrive\victim\RestorePointManager" -ItemType Directory -Force
    Set-Content "$victim\precious.txt" 'x'
    $planted = "$env:ProgramData\Jornada365"
    [void](New-Item $planted -ItemType Junction -Target (Split-Path $victim))
    Invoke-Engine
    Assert (Test-Path "$victim\precious.txt") 'The file behind the link was deleted.'
    Assert (-not (Test-Path $planted)) 'The link is still there.'
    [void](New-Item $planted -ItemType Directory)
    [void](New-Item "$planted\RestorePointManager" -ItemType Junction -Target $victim)
    Invoke-Engine
    Assert (Test-Path "$victim\precious.txt") 'The file behind the second link was deleted.'
}

Test 'installing the same package again repairs everything' {
    Wait-Until { (Get-ScheduledTask @task).State -ne 'Running' } 600 'the previous run'
    Unregister-ScheduledTask @task -Confirm:$false
    Remove-Item $exe, $sourceKey
    Invoke-Msi "/i `"$msi`" $allowServer"
    Assert (Test-Path $exe) 'The program was not repaired.'
    Assert (Get-ScheduledTask @task) 'The task was not repaired.'
    Assert (Get-Value $sourceKey 'EventMessageFile') 'The event source was not repaired.'
}

if ($NextPackages) {
    Test 'upgrade while the engine is waiting, without a restart' {
        Wait-Until { (Get-ScheduledTask @task).State -ne 'Running' } 600 'the previous run'
        $before = Get-Value $stateKey 'LastCreatedName'
        if ($isClient) {
            # The engine waits for restore points that are due in less than 14 minutes.
            $minute = (Get-Date).AddMinutes(10)
            Set-Policy @{ Frequency = 2; TimeOfDay = $minute.ToString('HH:mm') }
            Start-ScheduledTask @task
            Wait-Until { Get-Process RestorePointManager -ErrorAction Ignore } 30 'the engine to start'
            Start-Sleep -Seconds 5
            Assert (Get-Process RestorePointManager -ErrorAction Ignore) 'The engine did not wait for the restore point.'
        }
        $watch = [Diagnostics.Stopwatch]::StartNew()
        Invoke-Msi "/i `"$(Join-Path (Resolve-Path $NextPackages) (Split-Path $msi -Leaf))`" $allowServer"
        Write-Result ('      upgraded in {0:n1} s' -f $watch.Elapsed.TotalSeconds)
        $products = @(Get-InstalledProduct)
        Assert-Equal $products.Count 1 'Entries in the installed apps'
        Assert-Equal $products[0].GetValue('DisplayVersion') '99.0.0' 'Version'
        Assert (Test-Path $exe) 'The program is missing.'
        Assert (Get-ScheduledTask @task) 'The task is missing.'
        Assert-Equal (Get-Value $stateKey 'LastCreatedName') $before 'The saved state was lost: LastCreatedName'
        Set-Policy @{ Frequency = $null; TimeOfDay = $null }
    }
    Test 'an older version does not replace a newer one' {
        Invoke-Msi "/i `"$msi`" $allowServer" 1603
        Assert-Equal @(Get-InstalledProduct)[0].GetValue('DisplayVersion') '99.0.0' 'Version'
    }
}

$uninstallation = {
    if (Test-Path "$logs\RestorePointManager.log") { $script:savedLog += Get-Content "$logs\RestorePointManager.log" -Raw }
    $points = if ($isClient) { @(Get-RestorePoint).Count } else { 0 }
    $script = Join-Path (Split-Path $PSScriptRoot) 'scripts\Uninstall-RestorePointManager.ps1'
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File $script | Out-Host
    Assert-Equal $LASTEXITCODE 0 'Exit code'
    foreach ($path in (Split-Path $folder), $logs, 'HKLM:\SOFTWARE\Jornada365', $sourceKey, "$env:SystemRoot\System32\Tasks\Jornada365") {
        if (Test-Path $path) { throw "$path is still there: $(Get-ChildItem $path -Recurse)" }
    }
    Assert-Equal @(Get-InstalledProduct).Count 0 'Entries in the installed apps'
    Assert (Test-Path $policyKey) 'The policies belong to Intune and must stay.'
    if ($isClient) { Assert-Equal @(Get-RestorePoint).Count $points 'Restore points' }
}
Test 'uninstallation leaves nothing behind' $uninstallation

if ($isClient) {
    Test 'the install script installs exactly the package of its version' {
        $script = Join-Path $Packages 'Install-RestorePointManager.ps1'
        $changed = "$env:TEMP\changed.msi"
        [IO.File]::WriteAllBytes($changed, [IO.File]::ReadAllBytes($msi) + [byte]0)
        powershell.exe -NoProfile -ExecutionPolicy Bypass -File $script -Msi $changed | Out-Host
        Assert-Equal $LASTEXITCODE 1 'Exit code with a changed package'
        Assert (-not (Test-Path $exe)) 'A changed package was installed.'
        powershell.exe -NoProfile -ExecutionPolicy Bypass -File $script -Msi $msi | Out-Host
        Assert-Equal $LASTEXITCODE 0 'Exit code'
        $detect = Join-Path (Split-Path $PSScriptRoot) 'scripts\Detect-RestorePointManager.ps1'
        powershell.exe -NoProfile -ExecutionPolicy Bypass -File $detect | Out-Host
        Assert-Equal $LASTEXITCODE 0 'Exit code of the detection script'
        Assert (-not (Get-ChildItem (Split-Path $folder) -Filter 'Setup-*')) 'The temporary folder is still there.'
    }
    Test 'the first restore point of a new device' {
        Wait-Until { (Get-ScheduledTask @task).State -ne 'Running' } 600 'the first run'
        Assert-Equal (Get-Value $stateKey 'LastResult') 'Created' "Result ($(Get-Value $stateKey 'LastMessage'))"
    }
}

if ($isClient -and $architecture -eq 'arm64') {
    Test 'the x64 package also works on ARM64' {
        Invoke-Msi "/i `"$(Join-Path $Packages 'RestorePointManager-x64.msi')`""
        Assert-Equal @(Get-InstalledProduct).Count 1 'Entries in the installed apps'
        & $exe create --name 'Emulated' | Out-Host
        Assert-Equal $LASTEXITCODE 0 'Exit code'
    }
    Test 'uninstallation of the x64 package leaves nothing behind' $uninstallation
}

$text = $report -join "`n"
if ($savedLog) { $text += "`n`nEngine log`n$savedLog" }
Write-Host "::notice title=Installer tests on ${architecture}::$(($text -replace '%', '%25') -replace '\r?\n', '%0A')"
if ($failed) { throw "$failed tests failed." }
