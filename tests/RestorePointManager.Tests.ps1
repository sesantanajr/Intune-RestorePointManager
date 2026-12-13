#Requires -Modules @{ ModuleName = 'Pester'; ModuleVersion = '5.5.0' }
<#
    Unit tests of the engine logic (no administrator rights needed).
    Invoke-Pester -Path .\tests\RestorePointManager.Tests.ps1 -Output Detailed
#>

BeforeAll {
    $repo = Split-Path -Parent $PSScriptRoot
    . (Join-Path $repo 'src\RestorePointManager.ps1')
    $script:Inv = [Globalization.CultureInfo]::InvariantCulture
    function New-TestDate([string]$Text) { [datetime]::ParseExact($Text, 'yyyy-MM-dd HH:mm', [Globalization.CultureInfo]::InvariantCulture) }
    function New-TestPolicy([hashtable]$Override = @{}) {
        $p = [ordered]@{
            Frequency = 2; IntervalHours = 24; TimeOfDay = (New-TimeSpan -Hours 12); DayOfWeek = 1; DayOfMonth = 1
            CreateAtStartup = $false
        }
        foreach ($k in $Override.Keys) { $p[$k] = $Override[$k] }
        [pscustomobject]$p
    }
}

Describe 'Resolve-RpmName' {
    It 'replaces English placeholders' {
        Resolve-RpmName -Template 'Intune - {DATE} {TIME}' -Now (New-TestDate '2026-12-12 14:30') -DateFormat 'yyyy-MM-dd' -TimeFormat 'HH:mm' |
            Should -Be 'Intune - 2026-12-12 14:30'
    }
    It 'replaces Portuguese placeholders, case-insensitively, keeping "/" literally' {
        Resolve-RpmName -Template 'Ponto {data} {Hora} - {COMPUTADOR}' -Now (New-TestDate '2026-12-12 08:05') -DateFormat 'dd/MM/yyyy' -TimeFormat 'HH:mm' -ComputerName 'PC01' |
            Should -Be 'Ponto 12/12/2026 08:05 - PC01'
    }
    It 'appends date and time when the template has no date or time placeholder' {
        Resolve-RpmName -Template 'Backup diario' -Now (New-TestDate '2026-01-02 03:04') -DateFormat 'yyyy-MM-dd' -TimeFormat 'HH:mm' |
            Should -Be 'Backup diario 2026-01-02 03:04'
    }
    It 'uses the default template when empty' {
        Resolve-RpmName -Template '' -Now (New-TestDate '2026-01-02 03:04') | Should -Be 'Intune - 2026-01-02 03:04'
    }
    It 'does not treat $ in values as regex substitutions' {
        Resolve-RpmName -Template '{COMPUTER} {DATE}' -Now (New-TestDate '2026-01-02 03:04') -ComputerName 'PC$1' -TimeFormat 'HH:mm' |
            Should -Be 'PC$1 2026-01-02'
    }
    It 'removes control characters, collapses spaces and limits the length' {
        $name = Resolve-RpmName -Template ("A`t`tB   {DATE} " + ('x' * 300)) -Now (New-TestDate '2026-01-02 03:04') -MaxLength 50
        $name.Length | Should -BeLessOrEqual 50
        $name | Should -Match '^A ?B 2026-01-02 x+$'
    }
}

Describe 'ConvertTo-RpmTimeOfDay' {
    It 'parses <Text>' -ForEach @(
        @{ Text = '12:00'; Expected = '12:00:00' }
        @{ Text = '8:30'; Expected = '08:30:00' }
        @{ Text = ' 23:59 '; Expected = '23:59:00' }
        @{ Text = '0730'; Expected = '07:30:00' }
    ) {
        (ConvertTo-RpmTimeOfDay -Text $Text).ToString() | Should -Be $Expected
    }
    It 'rejects <Text>' -ForEach @(@{ Text = '24:00' }, @{ Text = 'noon' }, @{ Text = '' }, @{ Text = '12:60' }) {
        ConvertTo-RpmTimeOfDay -Text $Text | Should -BeNullOrEmpty
    }
}

Describe 'Get-RpmLastSlot' {
    It 'daily: today when the time has passed' {
        Get-RpmLastSlot -Frequency 2 -Now (New-TestDate '2026-12-12 14:00') -TimeOfDay (New-TimeSpan -Hours 12) |
            Should -Be (New-TestDate '2026-12-12 12:00')
    }
    It 'daily: yesterday before the time' {
        Get-RpmLastSlot -Frequency 2 -Now (New-TestDate '2026-12-12 09:00') -TimeOfDay (New-TimeSpan -Hours 12) |
            Should -Be (New-TestDate '2026-12-11 12:00')
    }
    It 'weekly: last Monday (2026-12-12 is a Saturday)' {
        Get-RpmLastSlot -Frequency 3 -Now (New-TestDate '2026-12-12 09:00') -TimeOfDay (New-TimeSpan -Hours 8) -DayOfWeek 1 |
            Should -Be (New-TestDate '2026-12-07 08:00')
    }
    It 'weekly: same day before the time goes back a week' {
        Get-RpmLastSlot -Frequency 3 -Now (New-TestDate '2026-12-12 07:00') -TimeOfDay (New-TimeSpan -Hours 8) -DayOfWeek 6 |
            Should -Be (New-TestDate '2026-12-05 08:00')
    }
    It 'monthly: day 31 falls back to the last day of a short month' {
        Get-RpmLastSlot -Frequency 4 -Now (New-TestDate '2026-04-30 23:00') -TimeOfDay (New-TimeSpan -Hours 22) -DayOfMonth 31 |
            Should -Be (New-TestDate '2026-04-30 22:00')
    }
    It 'monthly: before the day goes to the previous month (clamped to February)' {
        Get-RpmLastSlot -Frequency 4 -Now (New-TestDate '2026-03-15 10:00') -TimeOfDay (New-TimeSpan -Hours 12) -DayOfMonth 30 |
            Should -Be (New-TestDate '2026-02-28 12:00')
    }
    It 'monthly: across the year boundary' {
        Get-RpmLastSlot -Frequency 4 -Now (New-TestDate '2026-01-01 08:00') -TimeOfDay (New-TimeSpan -Hours 12) -DayOfMonth 1 |
            Should -Be (New-TestDate '2025-12-01 12:00')
    }
    It 'returns nothing for interval and startup frequencies' {
        Get-RpmLastSlot -Frequency 1 -Now (Get-Date) | Should -BeNullOrEmpty
        Get-RpmLastSlot -Frequency 5 -Now (Get-Date) | Should -BeNullOrEmpty
    }
}

Describe 'Test-RpmDue' {
    It 'is due on the first run' {
        (Test-RpmDue -Policy (New-TestPolicy) -Now (Get-Date) -LastSatisfied $null -BootTime $null).Reason | Should -Be 'FirstRun'
    }
    It 'daily: due after the slot, catching up after the device was off' {
        $d = Test-RpmDue -Policy (New-TestPolicy) -Now (New-TestDate '2026-12-12 18:00') -LastSatisfied (New-TestDate '2026-12-10 12:01') -BootTime (New-TestDate '2026-12-12 17:55')
        $d.Due | Should -BeTrue
        $d.Reason | Should -Be 'Schedule'
    }
    It 'daily: not due twice for the same slot' {
        (Test-RpmDue -Policy (New-TestPolicy) -Now (New-TestDate '2026-12-12 18:00') -LastSatisfied (New-TestDate '2026-12-12 12:10') -BootTime $null).Due |
            Should -BeFalse
    }
    It 'interval: due within the tolerance before N hours' {
        $p = New-TestPolicy @{ Frequency = 1; IntervalHours = 6 }
        (Test-RpmDue -Policy $p -Now (New-TestDate '2026-12-12 17:57') -LastSatisfied (New-TestDate '2026-12-12 12:00') -BootTime $null).Due | Should -BeTrue
        (Test-RpmDue -Policy $p -Now (New-TestDate '2026-12-12 17:50') -LastSatisfied (New-TestDate '2026-12-12 12:00') -BootTime $null).Due | Should -BeFalse
    }
    It 'startup frequency: due once per boot' {
        $p = New-TestPolicy @{ Frequency = 5 }
        (Test-RpmDue -Policy $p -Now (New-TestDate '2026-12-12 09:10') -LastSatisfied (New-TestDate '2026-12-11 09:10') -BootTime (New-TestDate '2026-12-12 09:00')).Reason | Should -Be 'Startup'
        (Test-RpmDue -Policy $p -Now (New-TestDate '2026-12-12 10:10') -LastSatisfied (New-TestDate '2026-12-12 09:10') -BootTime (New-TestDate '2026-12-12 09:00')).Due | Should -BeFalse
    }
    It 'also at startup in addition to the schedule' {
        $p = New-TestPolicy @{ CreateAtStartup = $true }
        (Test-RpmDue -Policy $p -Now (New-TestDate '2026-12-12 13:00') -LastSatisfied (New-TestDate '2026-12-12 12:05') -BootTime (New-TestDate '2026-12-12 12:50')).Reason | Should -Be 'Startup'
    }
    It 'a last run in the future (clock moved back) does not block creation' {
        (Test-RpmDue -Policy (New-TestPolicy) -Now (New-TestDate '2026-12-12 13:00') -LastSatisfied (New-TestDate '2027-01-01 00:00') -BootTime $null).Due | Should -BeTrue
    }
}

Describe 'Select-RpmRestorePointToRemove' {
    It 'removes only the oldest restore points owned by the solution' {
        Select-RpmRestorePointToRemove -Existing @(10, 11, 12, 13, 14, 15) -Owned @(11, 13, 14, 15) -MaxRestorePoints 2 |
            Should -Be @(11, 13)
    }
    It 'removes nothing with no limit or below the limit' {
        @(Select-RpmRestorePointToRemove -Existing @(1, 2, 3) -Owned @(1, 2, 3) -MaxRestorePoints 0).Count | Should -Be 0
        @(Select-RpmRestorePointToRemove -Existing @(1, 2, 3) -Owned @(1, 2, 3) -MaxRestorePoints 3).Count | Should -Be 0
    }
    It 'ignores owned numbers that no longer exist' {
        Select-RpmRestorePointToRemove -Existing @(5, 6) -Owned @(1, 2, 5, 6) -MaxRestorePoints 1 | Should -Be @(5)
    }
}

Describe 'Date round trip' {
    It 'keeps the local time' {
        $now = Get-Date
        (ConvertFrom-RpmDateString -Text (ConvertTo-RpmDateString -Date $now)) | Should -Be $now
    }
    It 'returns nothing for invalid text' {
        ConvertFrom-RpmDateString -Text 'garbage' | Should -BeNullOrEmpty
    }
}

Describe 'Get-RpmPolicy' {
    BeforeEach {
        $script:TestKey = 'HKCU:\Software\Jornada365Tests\RestorePointManager'
        Remove-Item -LiteralPath $script:TestKey -Recurse -Force -ErrorAction SilentlyContinue
        New-Item -Path $script:TestKey -Force | Out-Null
    }
    AfterAll {
        Remove-Item -LiteralPath 'HKCU:\Software\Jornada365Tests' -Recurse -Force -ErrorAction SilentlyContinue
    }
    It 'uses the documented defaults when nothing is configured' {
        $p = Get-RpmPolicy -Path $script:TestKey
        $p.Enabled | Should -BeFalse
        $p.NameTemplate | Should -Be 'Intune - {DATE} {TIME}'
        $p.Frequency | Should -Be 2
        $p.TimeOfDay | Should -Be (New-TimeSpan -Hours 12)
        $p.RestorePointType | Should -Be 12
        $p.MaxRestorePoints | Should -Be 0
        $p.Warnings.Count | Should -Be 0
    }
    It 'reads the values written by the ADMX' {
        New-ItemProperty -LiteralPath $script:TestKey -Name Enabled -Value 1 -PropertyType DWord | Out-Null
        New-ItemProperty -LiteralPath $script:TestKey -Name NameTemplate -Value 'Ponto {DATA}' -PropertyType String | Out-Null
        New-ItemProperty -LiteralPath $script:TestKey -Name Frequency -Value 3 -PropertyType DWord | Out-Null
        New-ItemProperty -LiteralPath $script:TestKey -Name TimeOfDay -Value '08:30' -PropertyType String | Out-Null
        New-ItemProperty -LiteralPath $script:TestKey -Name DayOfWeek -Value 5 -PropertyType DWord | Out-Null
        New-ItemProperty -LiteralPath $script:TestKey -Name MaxRestorePoints -Value 7 -PropertyType DWord | Out-Null
        $p = Get-RpmPolicy -Path $script:TestKey
        $p.Enabled | Should -BeTrue
        $p.NameTemplate | Should -Be 'Ponto {DATA}'
        $p.Frequency | Should -Be 3
        $p.TimeOfDay | Should -Be (New-TimeSpan -Hours 8 -Minutes 30)
        $p.DayOfWeek | Should -Be 5
        $p.MaxRestorePoints | Should -Be 7
    }
    It 'falls back to defaults and warns on invalid values' {
        New-ItemProperty -LiteralPath $script:TestKey -Name Frequency -Value 9 -PropertyType DWord | Out-Null
        New-ItemProperty -LiteralPath $script:TestKey -Name TimeOfDay -Value '25:99' -PropertyType String | Out-Null
        New-ItemProperty -LiteralPath $script:TestKey -Name RestorePointType -Value 5 -PropertyType DWord | Out-Null
        $p = Get-RpmPolicy -Path $script:TestKey
        $p.Frequency | Should -Be 2
        $p.TimeOfDay | Should -Be (New-TimeSpan -Hours 12)
        $p.RestorePointType | Should -Be 12
        $p.Warnings.Count | Should -Be 3
    }
}

Describe 'Generated scripts' {
    It '<_> parses without errors' -ForEach @('Install-RestorePointManager.ps1', 'Detect-RestorePointManager.ps1', 'Uninstall-RestorePointManager.ps1') {
        $errors = $null
        [void][Management.Automation.Language.Parser]::ParseFile((Join-Path (Split-Path -Parent $PSScriptRoot) "scripts\$_"), [ref]$null, [ref]$errors)
        $errors.Count | Should -Be 0 -Because ($errors | Out-String)
    }
}
