#Requires -Modules @{ ModuleName = 'Pester'; ModuleVersion = '5.5.0' }
<#
    End-to-end test of install -> engine -> detection -> uninstall. Changes the machine:
    run only as administrator on a disposable machine or CI runner.
    Invoke-Pester -Path .\tests\Install.E2E.Tests.ps1 -Output Detailed

    On Windows Server (CI runners) System Restore does not exist, so the engine is expected to report
    "Failed"; on Windows 10/11 with System Protection it reports "Created".
#>

BeforeAll {
    $principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
    if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw 'The E2E tests must run as administrator.'
    }
    $repo = Split-Path -Parent $PSScriptRoot
    $script:Ps = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    $script:Root = Join-Path $env:ProgramData 'Jornada365\RestorePointManager'
    $script:Engine = Join-Path $script:Root 'RestorePointManager.ps1'
    $script:PolicyKey = 'HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager'
    $script:StateKey = 'HKLM:\SOFTWARE\Jornada365\RestorePointManager\State'
    $script:Install = Join-Path $repo 'scripts\Install-RestorePointManager.ps1'
    $script:Detect = Join-Path $repo 'scripts\Detect-RestorePointManager.ps1'
    $script:Uninstall = Join-Path $repo 'scripts\Uninstall-RestorePointManager.ps1'
    function Invoke-Script([string]$Path, [string[]]$Arguments = @()) {
        $out = & $script:Ps -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $Path @Arguments 2>&1
        [pscustomobject]@{ ExitCode = $LASTEXITCODE; Output = ($out | Out-String) }
    }
    function Get-State([string]$Name) { (Get-ItemProperty -LiteralPath $script:StateKey -Name $Name -ErrorAction Stop).$Name }
}

AfterAll {
    Remove-Item -LiteralPath 'HKLM:\SOFTWARE\Policies\Jornada365' -Recurse -Force -ErrorAction SilentlyContinue
}

Describe 'Install, run, detect and uninstall' {
    It 'detection reports NotInstalled before installation' {
        (Invoke-Script $script:Detect).ExitCode | Should -Be 1
    }
    It 'installs the engine, the event source and the scheduled task' {
        $r = Invoke-Script $script:Install @('-NoStart')
        $r.ExitCode | Should -Be 0 -Because $r.Output
        Test-Path -LiteralPath $script:Engine | Should -BeTrue
        $task = Get-ScheduledTask -TaskPath '\Jornada365\' -TaskName 'RestorePointManager'
        $task.Principal.UserId | Should -Match 'SYSTEM|S-1-5-18'
        @($task.Triggers).Count | Should -Be 2
        [Diagnostics.EventLog]::SourceExists('RestorePointManager') | Should -BeTrue
    }
    It 'protects the folder: standard users can only read' {
        $acl = Get-Acl -LiteralPath $script:Root
        $acl.AreAccessRulesProtected | Should -BeTrue
        $users = $acl.Access | Where-Object { $_.IdentityReference.Translate([Security.Principal.SecurityIdentifier]).Value -eq 'S-1-5-32-545' }
        ($users.FileSystemRights -band [Security.AccessControl.FileSystemRights]::Write) | Should -Be 0
        $owner = (New-Object Security.Principal.NTAccount($acl.Owner)).Translate([Security.Principal.SecurityIdentifier]).Value
        $owner | Should -Be 'S-1-5-32-544'
    }
    It 'is idempotent' {
        (Invoke-Script $script:Install @('-NoStart')).ExitCode | Should -Be 0
    }
    It 'detection reports OK after installation' {
        $r = Invoke-Script $script:Detect
        $r.ExitCode | Should -Be 0 -Because $r.Output
        $r.Output | Should -Match '^OK '
    }
    It 'detection reports Outdated when the engine file is modified' {
        Add-Content -LiteralPath $script:Engine -Value '# tampered'
        (Invoke-Script $script:Detect).ExitCode | Should -Be 1
        (Invoke-Script $script:Install @('-NoStart')).ExitCode | Should -Be 0
        (Invoke-Script $script:Detect).ExitCode | Should -Be 0
    }
    It 'does nothing while the policy is not enabled' {
        Remove-Item -LiteralPath $script:PolicyKey -Recurse -Force -ErrorAction SilentlyContinue
        (Invoke-Script $script:Engine).ExitCode | Should -Be 0
        Get-State 'LastResult' | Should -Be 'NotEnabled'
    }
    It 'tries to create a restore point when the policy is enabled' {
        New-Item -Path $script:PolicyKey -Force | Out-Null
        New-ItemProperty -LiteralPath $script:PolicyKey -Name Enabled -Value 1 -PropertyType DWord -Force | Out-Null
        New-ItemProperty -LiteralPath $script:PolicyKey -Name NameTemplate -Value 'E2E {DATA} {HORA}' -PropertyType String -Force | Out-Null
        $r = Invoke-Script $script:Engine
        $result = Get-State 'LastResult'
        $result | Should -BeIn @('Created', 'Failed') -Because (Get-State 'LastMessage')
        if ($result -eq 'Created') {
            $r.ExitCode | Should -Be 0
            Get-State 'LastCreatedName' | Should -Match '^E2E \d{4}-\d{2}-\d{2} \d{2}:\d{2}$'
        }
        else {
            $r.ExitCode | Should -Be 1
            Get-State 'LastMessage' | Should -Match 'E2E \d{4}-\d{2}-\d{2} \d{2}:\d{2}'
        }
    }
    It 'the scheduled task runs the engine as SYSTEM' {
        Set-ItemProperty -LiteralPath $script:StateKey -Name 'LastRun' -Value ''
        Start-ScheduledTask -TaskPath '\Jornada365\' -TaskName 'RestorePointManager'
        $deadline = (Get-Date).AddMinutes(3)
        do { Start-Sleep -Seconds 3 } while ((Get-State 'LastRun') -eq '' -and (Get-Date) -lt $deadline)
        Get-State 'LastRun' | Should -Not -BeNullOrEmpty
        Test-Path -LiteralPath (Join-Path $script:Root 'Logs\RestorePointManager.log') | Should -BeTrue
    }
    It 'uninstalls everything except the policy key' {
        do { Start-Sleep -Seconds 2 } while ((Get-ScheduledTask -TaskPath '\Jornada365\' -TaskName 'RestorePointManager').State -eq 'Running')
        $r = Invoke-Script $script:Uninstall
        $r.ExitCode | Should -Be 0 -Because $r.Output
        Get-ScheduledTask -TaskPath '\Jornada365\' -TaskName 'RestorePointManager' -ErrorAction SilentlyContinue | Should -BeNullOrEmpty
        Test-Path -LiteralPath $script:Root | Should -BeFalse
        Test-Path -LiteralPath 'HKLM:\SOFTWARE\Jornada365\RestorePointManager' | Should -BeFalse
        Test-Path -LiteralPath $script:PolicyKey | Should -BeTrue
        (Invoke-Script $script:Detect).ExitCode | Should -Be 1
    }
}
