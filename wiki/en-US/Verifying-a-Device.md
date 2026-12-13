**English** · [Português (Brasil)](Conferindo-um-Dispositivo)

# Verifying a device

Run these in an **elevated** Windows PowerShell on the device.

## 1. The policy arrived

```powershell
Get-ItemProperty HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager
```

You should see `Enabled : 1` and the values you configured. Nothing here means the profile has not reached the device yet (sync it) or the device is not in the assigned group. In Intune: **Devices** > the device > **Device configuration** shows the profile state.

## 2. The engine is installed

```powershell
Get-ScheduledTask -TaskPath '\Jornada365\' -TaskName RestorePointManager | Get-ScheduledTaskInfo
Test-Path "$env:ProgramData\Jornada365\RestorePointManager\RestorePointManager.ps1"
```

`LastTaskResult`: 0 = the last run finished without error (whatever it decided); 1 = the engine reported `Failed` or `Error` (see `LastResult`); 267011 = the task has not run yet.

In Intune, the script result per device is under **Devices** > **Scripts and remediations** > **Platform scripts** > the script > **Device status**.

## 3. State

```powershell
Get-ItemProperty HKLM:\SOFTWARE\Jornada365\RestorePointManager\State
```

| Value | Meaning |
| --- | --- |
| `LastRun` | Last check |
| `LastResult` | What it decided (table below) |
| `LastMessage` | Details of the last result |
| `LastSatisfied` | Last time the schedule was met |
| `LastCreatedName` / `LastCreatedTime` / `LastCreatedSequence` | Last restore point created by the solution |
| `OwnedSequences` | Sequence numbers of the restore points it created (used by retention) |
| `AppliedMaxStoragePercent` | Last disk limit applied |
| `EngineVersion`, `InstalledVersion`, `InstalledEngineSha256`, `InstalledAt` | Installed version |

### LastResult values

| Value | Meaning | Action |
| --- | --- | --- |
| `Created` | A restore point was created now | None |
| `NotDue` | Nothing due yet | None |
| `NotEnabled` | The *Turn on scheduled restore points* policy is not enabled on this device | Check the profile and its assignment |
| `DisabledByWindowsPolicy` | The Windows policy *Turn off System Restore* (`DisableSR`) is on | Remove that policy, or accept that restore points are off |
| `WaitingForACPower` | Due, but on battery with *Do not create on battery power* | Connect the charger |
| `SkippedRecentRestorePoint` | Another restore point is newer than *Skip if ... N minutes* | None |
| `Failed` | Windows refused or did not create it | Read `LastMessage`; see [Troubleshooting](Troubleshooting) |
| `Error` | Unexpected error in the engine | Read the log |

## 4. Restore points

```powershell
Get-ComputerRestorePoint | Sort-Object SequenceNumber | Format-Table SequenceNumber, CreationTime, Description
```

Or open `rstrui.exe` (*System Restore*) and tick *Show more restore points*.

## Log

`%ProgramData%\Jornada365\RestorePointManager\Logs\RestorePointManager.log` (rotated at 1 MB, one `.1` copy kept). The installer writes `Install.log` in the same folder.

```powershell
Get-Content "$env:ProgramData\Jornada365\RestorePointManager\Logs\RestorePointManager.log" -Tail 30
```

## Events

Event Viewer > **Windows Logs** > **Application**, source **RestorePointManager**:

| ID | Level | Meaning |
| --- | --- | --- |
| 1000 | Information | Restore point created |
| 1001 | Error | Restore point not created |
| 1002 | Information | Restore point removed by retention |
| 1003 | Information | Skipped because of a recent restore point |

```powershell
Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'RestorePointManager' } -MaxEvents 20
```

## Create one now

Ignores the schedule and the conditions (the policy must still be enabled) and applies the name and retention rules:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$env:ProgramData\Jornada365\RestorePointManager\RestorePointManager.ps1" -Force
```

Or run the task: `Start-ScheduledTask -TaskPath '\Jornada365\' -TaskName RestorePointManager` (follows the schedule).
