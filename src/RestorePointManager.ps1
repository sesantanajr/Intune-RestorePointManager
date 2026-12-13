#Requires -Version 5.1
<#
.SYNOPSIS
    Restore Point Manager engine: creates Windows System Restore points on the schedule defined by policy.

.DESCRIPTION
    Runs as SYSTEM from the built-in scheduled task \Jornada365\RestorePointManager (every 15 minutes and
    5 minutes after startup). Reads the policy values written by the RestorePointManager.admx policy
    (Intune imported ADMX or Group Policy) from HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager,
    decides whether a restore point is due and creates it with the native SystemRestore WMI class.
    No third-party software: Windows PowerShell 5.1, WMI/CIM, Task Scheduler, vssadmin and srclient.dll.

    State (for reporting and detection): HKLM\SOFTWARE\Jornada365\RestorePointManager\State
    Log: %ProgramData%\Jornada365\RestorePointManager\Logs\RestorePointManager.log
    Events: Application log, source RestorePointManager (1000 created, 1001 failed, 1002 removed, 1003 skipped).

.PARAMETER Force
    Creates a restore point now, ignoring the schedule and the conditions (battery, recent restore point).
    The policy must still be enabled and System Restore must not be turned off by Windows policy.

.NOTES
    https://github.com/sesantanajr/Intune-RestorePointManager - MIT License - Jornada 365
    This file is embedded in scripts\Install-RestorePointManager.ps1 by tools\build.py. Keep it ASCII only.
#>
[CmdletBinding()]
param(
    [switch]$Force
)

Set-StrictMode -Version 2.0
$ErrorActionPreference = 'Stop'

$script:RpmVersion  = '1.0.0'
$script:PolicyKey   = 'HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager'
$script:StateKey    = 'HKLM:\SOFTWARE\Jornada365\RestorePointManager\State'
$script:LogFile     = Join-Path $env:ProgramData 'Jornada365\RestorePointManager\Logs\RestorePointManager.log'
$script:EventSource = 'RestorePointManager'
$script:SrKey       = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore'
$script:SrPolicyKey = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\SystemRestore'

$script:DefaultNameTemplate = 'Intune - {DATE} {TIME}'
$script:DefaultDateFormat   = 'yyyy-MM-dd'
$script:DefaultTimeFormat   = 'HH:mm'
$script:MaxNameLength       = 200

#region Logging and registry helpers

function Write-RpmLog {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)][string]$Message,
        [ValidateSet('INFO', 'WARN', 'ERROR')][string]$Level = 'INFO'
    )
    $line = '{0} [{1}] {2}' -f (Get-Date).ToString('yyyy-MM-dd HH:mm:ss', [Globalization.CultureInfo]::InvariantCulture), $Level, $Message
    Write-Verbose $line
    try {
        $dir = Split-Path -Parent $script:LogFile
        if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
        if ((Test-Path -LiteralPath $script:LogFile) -and ((Get-Item -LiteralPath $script:LogFile).Length -gt 1MB)) {
            Move-Item -LiteralPath $script:LogFile -Destination ($script:LogFile + '.1') -Force
        }
        Add-Content -LiteralPath $script:LogFile -Value $line -Encoding UTF8
    }
    catch {
        Write-Verbose ('Could not write the log file: {0}' -f $_.Exception.Message)
    }
}

function Write-RpmEvent {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)][int]$EventId,
        [ValidateSet('Information', 'Warning', 'Error')][string]$EntryType = 'Information',
        [Parameter(Mandatory = $true)][string]$Message
    )
    try {
        if ([Diagnostics.EventLog]::SourceExists($script:EventSource)) {
            Write-EventLog -LogName Application -Source $script:EventSource -EventId $EventId -EntryType $EntryType -Message $Message
        }
    }
    catch {
        Write-Verbose ('Could not write the event log: {0}' -f $_.Exception.Message)
    }
}

function Get-RpmRegistryValue {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string]$Name,
        $Default = $null
    )
    try {
        $item = Get-ItemProperty -LiteralPath $Path -Name $Name -ErrorAction Stop
        return $item.$Name
    }
    catch {
        return $Default
    }
}

function Set-RpmStateValue {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param(
        [Parameter(Mandatory = $true)][string]$Name,
        [Parameter(Mandatory = $true)][AllowEmptyString()][AllowEmptyCollection()]$Value,
        [ValidateSet('String', 'DWord', 'MultiString')][string]$Type = 'String',
        [string]$Path = $script:StateKey
    )
    if (-not $PSCmdlet.ShouldProcess("$Path\$Name", 'Set')) { return }
    if (-not (Test-Path -LiteralPath $Path)) { New-Item -Path $Path -Force | Out-Null }
    New-ItemProperty -LiteralPath $Path -Name $Name -Value $Value -PropertyType $Type -Force | Out-Null
}

function ConvertTo-RpmDateString {
    param([Parameter(Mandatory = $true)][datetime]$Date)
    return $Date.ToString('o', [Globalization.CultureInfo]::InvariantCulture)
}

function ConvertFrom-RpmDateString {
    param([AllowNull()][AllowEmptyString()][string]$Text)
    if ([string]::IsNullOrWhiteSpace($Text)) { return $null }
    $parsed = [datetime]::MinValue
    $ok = [datetime]::TryParse($Text, [Globalization.CultureInfo]::InvariantCulture,
        [Globalization.DateTimeStyles]::RoundtripKind, [ref]$parsed)
    if (-not $ok) { return $null }
    if ($parsed.Kind -eq [DateTimeKind]::Utc) { $parsed = $parsed.ToLocalTime() }
    return $parsed
}

#endregion

#region Policy

function Read-RpmInt {
    param(
        [string]$Path, [string]$Name, [int]$Default, [int]$Min, [int]$Max,
        [System.Collections.Generic.List[string]]$Warnings
    )
    $raw = Get-RpmRegistryValue -Path $Path -Name $Name
    if ($null -eq $raw) { return $Default }
    $number = 0
    if (-not [int]::TryParse([string]$raw, [ref]$number) -or $number -lt $Min -or $number -gt $Max) {
        $Warnings.Add(('{0}="{1}" is outside {2}-{3}; using {4}.' -f $Name, $raw, $Min, $Max, $Default))
        return $Default
    }
    return $number
}

function Read-RpmString {
    param([string]$Path, [string]$Name, [string]$Default)
    $raw = Get-RpmRegistryValue -Path $Path -Name $Name
    if ($null -eq $raw -or [string]::IsNullOrWhiteSpace([string]$raw)) { return $Default }
    return ([string]$raw).Trim()
}

function ConvertTo-RpmTimeOfDay {
    param([AllowNull()][AllowEmptyString()][string]$Text)
    if ([string]::IsNullOrWhiteSpace($Text)) { return $null }
    $parsed = [datetime]::MinValue
    $formats = [string[]]@('H:mm', 'HH:mm', 'H:mm:ss', 'HH:mm:ss', 'HHmm')
    if ([datetime]::TryParseExact($Text.Trim(), $formats, [Globalization.CultureInfo]::InvariantCulture,
            [Globalization.DateTimeStyles]::None, [ref]$parsed)) {
        return $parsed.TimeOfDay
    }
    return $null
}

function Test-RpmFormat {
    param([string]$Format)
    try {
        $text = (Get-Date).ToString($Format, [Globalization.CultureInfo]::InvariantCulture)
        return -not [string]::IsNullOrWhiteSpace($text)
    }
    catch {
        return $false
    }
}

function Get-RpmPolicy {
    <#
    .SYNOPSIS
        Reads and validates the policy. Invalid values fall back to the defaults and are reported in Warnings.
    #>
    [CmdletBinding()]
    param([string]$Path = $script:PolicyKey)

    $warnings = New-Object 'System.Collections.Generic.List[string]'

    $dateFormat = Read-RpmString -Path $Path -Name 'DateFormat' -Default $script:DefaultDateFormat
    if (-not (Test-RpmFormat -Format $dateFormat)) {
        $warnings.Add(('DateFormat="{0}" is not a valid format; using {1}.' -f $dateFormat, $script:DefaultDateFormat))
        $dateFormat = $script:DefaultDateFormat
    }
    $timeFormat = Read-RpmString -Path $Path -Name 'TimeFormat' -Default $script:DefaultTimeFormat
    if (-not (Test-RpmFormat -Format $timeFormat)) {
        $warnings.Add(('TimeFormat="{0}" is not a valid format; using {1}.' -f $timeFormat, $script:DefaultTimeFormat))
        $timeFormat = $script:DefaultTimeFormat
    }

    $timeText = Read-RpmString -Path $Path -Name 'TimeOfDay' -Default '12:00'
    $timeOfDay = ConvertTo-RpmTimeOfDay -Text $timeText
    if ($null -eq $timeOfDay) {
        $warnings.Add(('TimeOfDay="{0}" is not HH:mm; using 12:00.' -f $timeText))
        $timeOfDay = New-TimeSpan -Hours 12
    }

    $type = Read-RpmInt -Path $Path -Name 'RestorePointType' -Default 12 -Min 0 -Max 12 -Warnings $warnings
    if ($type -ne 0 -and $type -ne 12) {
        $warnings.Add(('RestorePointType={0} is not supported; using 12.' -f $type))
        $type = 12
    }

    return [pscustomobject]@{
        Enabled                = ((Read-RpmInt -Path $Path -Name 'Enabled' -Default 0 -Min 0 -Max 1 -Warnings $warnings) -eq 1)
        NameTemplate           = (Read-RpmString -Path $Path -Name 'NameTemplate' -Default $script:DefaultNameTemplate)
        DateFormat             = $dateFormat
        TimeFormat             = $timeFormat
        RestorePointType       = $type
        Frequency              = (Read-RpmInt -Path $Path -Name 'Frequency' -Default 2 -Min 1 -Max 5 -Warnings $warnings)
        IntervalHours          = (Read-RpmInt -Path $Path -Name 'IntervalHours' -Default 24 -Min 1 -Max 720 -Warnings $warnings)
        TimeOfDay              = $timeOfDay
        DayOfWeek              = (Read-RpmInt -Path $Path -Name 'DayOfWeek' -Default 1 -Min 0 -Max 6 -Warnings $warnings)
        DayOfMonth             = (Read-RpmInt -Path $Path -Name 'DayOfMonth' -Default 1 -Min 1 -Max 31 -Warnings $warnings)
        CreateAtStartup        = ((Read-RpmInt -Path $Path -Name 'CreateAtStartup' -Default 0 -Min 0 -Max 1 -Warnings $warnings) -eq 1)
        EnsureSystemProtection = ((Read-RpmInt -Path $Path -Name 'EnsureSystemProtection' -Default 0 -Min 0 -Max 1 -Warnings $warnings) -eq 1)
        MaxStoragePercent      = (Read-RpmInt -Path $Path -Name 'MaxStoragePercent' -Default 0 -Min 0 -Max 100 -Warnings $warnings)
        MaxRestorePoints       = (Read-RpmInt -Path $Path -Name 'MaxRestorePoints' -Default 0 -Min 0 -Max 64 -Warnings $warnings)
        SkipOnBattery          = ((Read-RpmInt -Path $Path -Name 'SkipOnBattery' -Default 0 -Min 0 -Max 1 -Warnings $warnings) -eq 1)
        SkipIfRecentMinutes    = (Read-RpmInt -Path $Path -Name 'SkipIfRecentMinutes' -Default 0 -Min 0 -Max 10080 -Warnings $warnings)
        Warnings               = $warnings.ToArray()
    }
}

#endregion

#region Pure logic (name and schedule)

function Resolve-RpmName {
    <#
    .SYNOPSIS
        Builds the restore point description from the template: {DATE}/{DATA}, {TIME}/{HORA}, {COMPUTER}/{COMPUTADOR}.
    #>
    [CmdletBinding()]
    param(
        [AllowEmptyString()][string]$Template,
        [Parameter(Mandatory = $true)][datetime]$Now,
        [string]$DateFormat = 'yyyy-MM-dd',
        [string]$TimeFormat = 'HH:mm',
        [string]$ComputerName = $env:COMPUTERNAME,
        [int]$MaxLength = 200
    )
    $culture = [Globalization.CultureInfo]::InvariantCulture
    $date = $Now.ToString($DateFormat, $culture)
    $time = $Now.ToString($TimeFormat, $culture)
    if ([string]::IsNullOrWhiteSpace($Template)) { $Template = 'Intune - {DATE} {TIME}' }
    if ($null -eq $ComputerName) { $ComputerName = '' }

    $hasStamp = $Template -match '\{(DATE|DATA|TIME|HORA)\}'
    # -replace is case-insensitive; "$" in the replacement must be escaped as "$$".
    $name = $Template -replace '\{(DATE|DATA)\}', $date.Replace('$', '$$')
    $name = $name -replace '\{(TIME|HORA)\}', $time.Replace('$', '$$')
    $name = $name -replace '\{(COMPUTER|COMPUTADOR)\}', $ComputerName.Replace('$', '$$')
    if (-not $hasStamp) { $name = '{0} {1} {2}' -f $name.TrimEnd(), $date, $time }

    $name = $name -replace '[\p{Cc}\p{Cf}]', ''
    $name = ($name -replace '\s{2,}', ' ').Trim()
    if ($name.Length -gt $MaxLength) {
        $cut = $MaxLength
        if ([char]::IsHighSurrogate($name[$cut - 1])) { $cut-- }
        $name = $name.Substring(0, $cut).TrimEnd()
    }
    if ([string]::IsNullOrWhiteSpace($name)) { $name = 'Intune - {0} {1}' -f $date, $time }
    return $name
}

function Get-RpmLastSlot {
    <#
    .SYNOPSIS
        Most recent scheduled moment at or before Now for daily (2), weekly (3) and monthly (4) frequencies.
    #>
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)][int]$Frequency,
        [Parameter(Mandatory = $true)][datetime]$Now,
        [timespan]$TimeOfDay = (New-TimeSpan -Hours 12),
        [ValidateRange(0, 6)][int]$DayOfWeek = 1,
        [ValidateRange(1, 31)][int]$DayOfMonth = 1
    )
    switch ($Frequency) {
        2 {
            $slot = $Now.Date.Add($TimeOfDay)
            if ($slot -gt $Now) { $slot = $Now.Date.AddDays(-1).Add($TimeOfDay) }
            return $slot
        }
        3 {
            $back = ([int]$Now.DayOfWeek - $DayOfWeek + 7) % 7
            $slot = $Now.Date.AddDays(-$back).Add($TimeOfDay)
            if ($slot -gt $Now) { $slot = $Now.Date.AddDays(-$back - 7).Add($TimeOfDay) }
            return $slot
        }
        4 {
            $first = New-Object DateTime ($Now.Year, $Now.Month, 1)
            $slot = $first.AddDays([Math]::Min($DayOfMonth, [DateTime]::DaysInMonth($Now.Year, $Now.Month)) - 1).Add($TimeOfDay)
            if ($slot -gt $Now) {
                $prev = $first.AddMonths(-1)
                $slot = $prev.AddDays([Math]::Min($DayOfMonth, [DateTime]::DaysInMonth($prev.Year, $prev.Month)) - 1).Add($TimeOfDay)
            }
            return $slot
        }
        default { return $null }
    }
}

function Test-RpmDue {
    <#
    .SYNOPSIS
        Decides whether a restore point is due. LastSatisfied is the last time the schedule was met
        (restore point created, or skipped because a recent restore point already existed).
    #>
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]$Policy,
        [Parameter(Mandatory = $true)][datetime]$Now,
        [AllowNull()]$LastSatisfied,
        [AllowNull()]$BootTime,
        [int]$ToleranceMinutes = 5
    )
    $result = { param($due, $reason) [pscustomobject]@{ Due = $due; Reason = $reason } }

    # A clock moved backwards would otherwise block creation until it catches up.
    if ($null -ne $LastSatisfied -and $LastSatisfied -gt $Now.AddMinutes(5)) { $LastSatisfied = $null }
    if ($null -eq $LastSatisfied) { return (& $result $true 'FirstRun') }

    if (($Policy.CreateAtStartup -or $Policy.Frequency -eq 5) -and $null -ne $BootTime -and $LastSatisfied -lt $BootTime) {
        return (& $result $true 'Startup')
    }

    switch ($Policy.Frequency) {
        1 {
            $elapsed = ($Now - $LastSatisfied).TotalMinutes
            if ($elapsed -ge ($Policy.IntervalHours * 60 - $ToleranceMinutes)) {
                return (& $result $true 'Interval')
            }
        }
        { $_ -in 2, 3, 4 } {
            $slot = Get-RpmLastSlot -Frequency $Policy.Frequency -Now $Now -TimeOfDay $Policy.TimeOfDay `
                -DayOfWeek $Policy.DayOfWeek -DayOfMonth $Policy.DayOfMonth
            if ($null -ne $slot -and $LastSatisfied -lt $slot) { return (& $result $true 'Schedule') }
        }
    }
    return (& $result $false 'NotDue')
}

#endregion

#region Windows System Restore

function Get-RpmRestorePoint {
    [CmdletBinding()]
    param()
    Add-Type -AssemblyName System.Management
    $points = @(Get-CimInstance -Namespace 'root/default' -ClassName 'SystemRestore' -ErrorAction Stop)
    $list = foreach ($p in $points) {
        [pscustomobject]@{
            SequenceNumber = [uint32]$p.SequenceNumber
            Description    = [string]$p.Description
            CreationTime   = [Management.ManagementDateTimeConverter]::ToDateTime([string]$p.CreationTime)
        }
    }
    if ($null -eq $list) { return @() }
    return @($list | Sort-Object -Property SequenceNumber)
}

function Test-RpmOnBattery {
    [CmdletBinding()]
    param()
    try {
        $batteries = @(Get-CimInstance -ClassName Win32_Battery -ErrorAction Stop)
        if ($batteries.Count -eq 0) { return $false }
        # BatteryStatus 1 = discharging (running on battery).
        return (@($batteries | Where-Object { $_.BatteryStatus -eq 1 }).Count -gt 0)
    }
    catch {
        return $false
    }
}

function Get-RpmBootTime {
    [CmdletBinding()]
    param()
    try { return (Get-CimInstance -ClassName Win32_OperatingSystem -ErrorAction Stop).LastBootUpTime }
    catch { return $null }
}

function New-RpmRestorePoint {
    <#
    .SYNOPSIS
        Creates a restore point with the SystemRestore WMI class and returns it (verified).
        Windows skips a restore point if another one exists within SystemRestorePointCreationFrequency
        minutes (default 1440); the value is set to 0 only for this call and restored right after.
    #>
    [CmdletBinding(SupportsShouldProcess = $true)]
    param(
        [Parameter(Mandatory = $true)][string]$Description,
        [ValidateSet(0, 12)][int]$RestorePointType = 12
    )
    if (-not $PSCmdlet.ShouldProcess($Description, 'Create restore point')) { return $null }

    $before = @(Get-RpmRestorePoint)
    $maxBefore = 0
    if ($before.Count -gt 0) { $maxBefore = ($before | Measure-Object -Property SequenceNumber -Maximum).Maximum }

    $hadValue = $false
    $oldValue = $null
    try {
        $oldValue = (Get-ItemProperty -LiteralPath $script:SrKey -Name 'SystemRestorePointCreationFrequency' -ErrorAction Stop).SystemRestorePointCreationFrequency
        $hadValue = $true
    }
    catch {
        $hadValue = $false
    }

    if (-not (Test-Path -LiteralPath $script:SrKey)) { New-Item -Path $script:SrKey -Force | Out-Null }
    New-ItemProperty -LiteralPath $script:SrKey -Name 'SystemRestorePointCreationFrequency' -Value 0 -PropertyType DWord -Force | Out-Null
    try {
        $arguments = @{
            Description      = $Description
            RestorePointType = [uint32]$RestorePointType
            EventType        = [uint32]100   # BEGIN_SYSTEM_CHANGE, as Checkpoint-Computer does
        }
        $call = Invoke-CimMethod -Namespace 'root/default' -ClassName 'SystemRestore' -MethodName 'CreateRestorePoint' -Arguments $arguments -ErrorAction Stop
        $code = [int64]$call.ReturnValue
    }
    finally {
        if ($hadValue) {
            New-ItemProperty -LiteralPath $script:SrKey -Name 'SystemRestorePointCreationFrequency' -Value $oldValue -PropertyType DWord -Force | Out-Null
        }
        else {
            Remove-ItemProperty -LiteralPath $script:SrKey -Name 'SystemRestorePointCreationFrequency' -ErrorAction SilentlyContinue
        }
    }

    if ($code -ne 0) {
        $hint = ''
        if ($code -eq 1058 -or $code -eq 2147943458 -or $code -eq -2147023838) {
            $hint = ' System Protection is off for the Windows drive or the service is disabled (SystemProtectionOff).'
        }
        throw ('SystemRestore.CreateRestorePoint returned {0}.{1}' -f $code, $hint)
    }

    $created = @(Get-RpmRestorePoint | Where-Object { $_.SequenceNumber -gt $maxBefore -and $_.Description -eq $Description })
    if ($created.Count -eq 0) {
        throw 'Windows reported success but no new restore point was found (System Protection may be off for the Windows drive: SystemProtectionOff).'
    }
    return $created[-1]
}

function Remove-RpmRestorePoint {
    <#
    .SYNOPSIS
        Deletes a restore point with the native srclient.dll SRRemoveRestorePoint. Returns $true on success.
    #>
    [CmdletBinding(SupportsShouldProcess = $true)]
    param([Parameter(Mandatory = $true)][uint32]$SequenceNumber)
    if (-not $PSCmdlet.ShouldProcess("Restore point $SequenceNumber", 'Remove')) { return $false }
    if (-not ('Jornada365.SrClient' -as [type])) {
        # Plain string on purpose: this file is embedded in a single-quoted here-string by tools/build.py.
        $signature = '[System.Runtime.InteropServices.DllImport("srclient.dll")] public static extern int SRRemoveRestorePoint(int index);'
        Add-Type -Namespace 'Jornada365' -Name 'SrClient' -MemberDefinition $signature
    }
    $code = [Jornada365.SrClient]::SRRemoveRestorePoint([int]$SequenceNumber)
    if ($code -ne 0) {
        Write-RpmLog -Level WARN -Message ('SRRemoveRestorePoint({0}) returned {1}.' -f $SequenceNumber, $code)
        return $false
    }
    return $true
}

function Select-RpmRestorePointToRemove {
    <#
    .SYNOPSIS
        Pure retention rule: of the restore points created by this solution that still exist,
        returns the oldest ones beyond MaxRestorePoints. Restore points not owned are never returned.
    #>
    [CmdletBinding()]
    param(
        [AllowEmptyCollection()][uint32[]]$Existing = @(),
        [AllowEmptyCollection()][uint32[]]$Owned = @(),
        [int]$MaxRestorePoints = 0
    )
    if ($MaxRestorePoints -le 0) { return @() }
    $mine = @($Existing | Where-Object { $Owned -contains $_ } | Sort-Object)
    $excess = $mine.Count - $MaxRestorePoints
    if ($excess -le 0) { return @() }
    return @($mine[0..($excess - 1)])
}

function Set-RpmProtection {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param()
    if (-not $PSCmdlet.ShouldProcess($env:SystemDrive, 'Enable System Protection')) { return }
    Enable-ComputerRestore -Drive ($env:SystemDrive + '\') -ErrorAction Stop
}

function Set-RpmStorageLimit {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param([Parameter(Mandatory = $true)][ValidateRange(1, 100)][int]$Percent)
    $applied = Get-RpmRegistryValue -Path $script:StateKey -Name 'AppliedMaxStoragePercent'
    if ($null -ne $applied -and [int]$applied -eq $Percent) { return }
    if (-not $PSCmdlet.ShouldProcess($env:SystemDrive, "Limit restore point storage to $Percent%")) { return }
    $vssadmin = Join-Path $env:SystemRoot 'System32\vssadmin.exe'
    $output = & $vssadmin 'Resize' 'ShadowStorage' "/For=$env:SystemDrive" "/On=$env:SystemDrive" "/MaxSize=$Percent%" 2>&1
    if ($LASTEXITCODE -eq 0) {
        Set-RpmStateValue -Name 'AppliedMaxStoragePercent' -Value $Percent -Type DWord
        Write-RpmLog -Message ('Restore point storage on {0} limited to {1}%.' -f $env:SystemDrive, $Percent)
    }
    else {
        Write-RpmLog -Level WARN -Message ('vssadmin resize shadowstorage failed ({0}): {1}' -f $LASTEXITCODE, (($output | Out-String).Trim()))
    }
}

#endregion

#region Main

function Write-RpmResult {
    param([string]$Result, [string]$Message)
    Set-RpmStateValue -Name 'LastResult' -Value $Result
    Set-RpmStateValue -Name 'LastMessage' -Value $Message
}

function Invoke-RpmMain {
    [CmdletBinding()]
    param([switch]$Force)

    $mutex = New-Object System.Threading.Mutex($false, 'Global\Jornada365.RestorePointManager')
    $acquired = $false
    try { $acquired = $mutex.WaitOne(0) }
    catch [System.Threading.AbandonedMutexException] { $acquired = $true }
    if (-not $acquired) {
        Write-RpmLog -Message 'Another instance is running; exiting.'
        $mutex.Dispose()
        return 0
    }

    try {
        $now = Get-Date
        Set-RpmStateValue -Name 'EngineVersion' -Value $script:RpmVersion
        Set-RpmStateValue -Name 'LastRun' -Value (ConvertTo-RpmDateString -Date $now)

        $policy = Get-RpmPolicy
        foreach ($warning in $policy.Warnings) { Write-RpmLog -Level WARN -Message $warning }

        if (-not $policy.Enabled) {
            Write-RpmResult -Result 'NotEnabled' -Message 'The policy "Turn on scheduled restore points" is not enabled.'
            return 0
        }
        if ([int](Get-RpmRegistryValue -Path $script:SrPolicyKey -Name 'DisableSR' -Default 0) -eq 1) {
            Write-RpmResult -Result 'DisabledByWindowsPolicy' -Message 'System Restore is turned off by Windows policy (DisableSR = 1).'
            Write-RpmLog -Level WARN -Message 'System Restore is turned off by Windows policy (DisableSR = 1); nothing done.'
            return 0
        }

        $lastSatisfied = ConvertFrom-RpmDateString -Text (Get-RpmRegistryValue -Path $script:StateKey -Name 'LastSatisfied')
        $owned = @(Get-RpmRegistryValue -Path $script:StateKey -Name 'OwnedSequences' -Default @() |
                Where-Object { $_ -match '^\d+$' } | ForEach-Object { [uint32]$_ })

        if (-not $Force) {
            $decision = Test-RpmDue -Policy $policy -Now $now -LastSatisfied $lastSatisfied -BootTime (Get-RpmBootTime)
            if (-not $decision.Due) {
                Write-RpmResult -Result 'NotDue' -Message 'No restore point is due.'
                return 0
            }
            if ($policy.SkipOnBattery -and (Test-RpmOnBattery)) {
                Write-RpmResult -Result 'WaitingForACPower' -Message 'A restore point is due; waiting for AC power.'
                Write-RpmLog -Message ('Restore point due ({0}) but the device is on battery; waiting.' -f $decision.Reason)
                return 0
            }
            if ($policy.SkipIfRecentMinutes -gt 0) {
                $newest = @(Get-RpmRestorePoint | Sort-Object -Property CreationTime)
                if ($newest.Count -gt 0 -and ($now - $newest[-1].CreationTime).TotalMinutes -lt $policy.SkipIfRecentMinutes) {
                    $msg = 'Skipped: restore point "{0}" was created at {1}.' -f $newest[-1].Description, $newest[-1].CreationTime.ToString('yyyy-MM-dd HH:mm', [Globalization.CultureInfo]::InvariantCulture)
                    Set-RpmStateValue -Name 'LastSatisfied' -Value (ConvertTo-RpmDateString -Date $now)
                    Write-RpmResult -Result 'SkippedRecentRestorePoint' -Message $msg
                    Write-RpmLog -Message $msg
                    Write-RpmEvent -EventId 1003 -Message $msg
                    return 0
                }
            }
            Write-RpmLog -Message ('Restore point due: {0}.' -f $decision.Reason)
        }
        else {
            Write-RpmLog -Message 'Restore point requested with -Force.'
        }

        if ($policy.EnsureSystemProtection) {
            try { Set-RpmProtection }
            catch { Write-RpmLog -Level WARN -Message ('Enable-ComputerRestore failed: {0}' -f $_.Exception.Message) }
        }

        $name = Resolve-RpmName -Template $policy.NameTemplate -Now $now -DateFormat $policy.DateFormat `
            -TimeFormat $policy.TimeFormat -MaxLength $script:MaxNameLength
        try {
            $point = New-RpmRestorePoint -Description $name -RestorePointType $policy.RestorePointType
        }
        catch {
            $msg = 'Restore point "{0}" was not created: {1}' -f $name, $_.Exception.Message
            Write-RpmResult -Result 'Failed' -Message $msg
            Write-RpmLog -Level ERROR -Message $msg
            Write-RpmEvent -EventId 1001 -EntryType Error -Message $msg
            return 1
        }

        $owned = @($owned) + $point.SequenceNumber
        Set-RpmStateValue -Name 'LastSatisfied' -Value (ConvertTo-RpmDateString -Date $now)
        Set-RpmStateValue -Name 'LastCreatedName' -Value $point.Description
        Set-RpmStateValue -Name 'LastCreatedTime' -Value (ConvertTo-RpmDateString -Date $point.CreationTime)
        Set-RpmStateValue -Name 'LastCreatedSequence' -Value ([int]$point.SequenceNumber) -Type DWord
        $msg = 'Restore point "{0}" created (sequence {1}).' -f $point.Description, $point.SequenceNumber
        Write-RpmLog -Message $msg
        Write-RpmEvent -EventId 1000 -Message $msg

        if ($policy.EnsureSystemProtection -and $policy.MaxStoragePercent -ge 1) {
            Set-RpmStorageLimit -Percent $policy.MaxStoragePercent
        }

        # Keep only the owned sequence numbers that still exist (Windows also purges old restore points).
        $existing = @(Get-RpmRestorePoint | ForEach-Object { $_.SequenceNumber })
        $owned = @($owned | Where-Object { $existing -contains $_ } | Sort-Object -Unique)
        foreach ($seq in (Select-RpmRestorePointToRemove -Existing $existing -Owned $owned -MaxRestorePoints $policy.MaxRestorePoints)) {
            if (Remove-RpmRestorePoint -SequenceNumber $seq) {
                $owned = @($owned | Where-Object { $_ -ne $seq })
                $removed = 'Restore point {0} removed (retention {1}).' -f $seq, $policy.MaxRestorePoints
                Write-RpmLog -Message $removed
                Write-RpmEvent -EventId 1002 -Message $removed
            }
        }
        Set-RpmStateValue -Name 'OwnedSequences' -Value ([string[]]@($owned | ForEach-Object { [string]$_ })) -Type MultiString

        Write-RpmResult -Result 'Created' -Message $msg
        return 0
    }
    catch {
        $msg = 'Unexpected error: {0}' -f $_.Exception.Message
        Write-RpmLog -Level ERROR -Message $msg
        try { Write-RpmResult -Result 'Error' -Message $msg } catch { Write-Verbose 'Could not save the state.' }
        return 1
    }
    finally {
        $mutex.ReleaseMutex()
        $mutex.Dispose()
    }
}

#endregion

# Dot-sourcing (". .\RestorePointManager.ps1", used by the tests) only loads the functions.
if ($MyInvocation.InvocationName -ne '.') {
    $exitCode = Invoke-RpmMain -Force:$Force | Select-Object -Last 1
    exit ([int]$exitCode)
}
