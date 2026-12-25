**English** · [Português (Brasil)](Conferindo-um-Dispositivo)

# Verifying a device

Open an elevated PowerShell on the device and keep the path of the program at hand:

```powershell
$rpm = "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe"
```

| Question | Command |
| --- | --- |
| Does it work? When is the next restore point? | `& $rpm status` |
| What is wrong, and how do I fix it? | `& $rpm diagnose` |
| Which restore points does the device have? | `& $rpm list` |
| Can it create one now? | `& $rpm create` |

The [command line](Command-Line) page has an example of each one.

## Results

`status` shows the health of the device and the result of the last check. Both are also in the registry and in the [Remediations](Engine-Deployment-Options#remediations-report-and-repair) report.

| Health | Result | Meaning | What to do |
| --- | --- | --- | --- |
| `Healthy` | `Created` | The last thing it did was to create a restore point | Nothing |
| `Healthy` | `NotDue` | No restore point is due yet | Nothing |
| `Healthy` | `SkippedRecentRestorePoint` | There was a recent restore point, so the scheduled one was skipped | Nothing |
| `Waiting` | `WaitingForACPower` | A restore point is due and the device is on battery | Plug it in |
| `Waiting` | `WaitingForDiskSpace` | A restore point is due and the drive has less than the minimum free space | Free some space, or lower the minimum |
| `Off` | `NotEnabled` | The policy *Turn on scheduled restore points* is not enabled on the device | Check the profile and its assignment |
| `Off` | `DisabledByWindowsPolicy` | The Windows policy *Turn off System Restore* is enabled | Remove it from the other profile or GPO |
| `Off` | `NotSupported` | Windows Server has no System Restore | Remove the server from the group |
| `Failing` | `Failed` | Windows refused the restore point | Run `diagnose` |
| `Failing` | `Error` | Something unexpected happened in the engine | Run `diagnose` and look at the log |

## Restore points

`& $rpm list` shows all restore points of the device, and which ones Restore Point Manager created. The users see the same list in *System Restore* (`rstrui.exe`), with **Show more restore points**.

## Events

They are in the **Application** log, with the source **RestorePointManager**. The Intune action **Collect diagnostics** brings this log too.

| ID | Level | Meaning |
| --- | --- | --- |
| 1000 | Information | A restore point was created |
| 1001 | Error | A restore point was not created, and why |
| 1002 | Information | A restore point was deleted by one of the limits |
| 1003 | Information | A restore point was skipped, because there is a recent one |
| 1004 | Information | System Protection was off and was turned on |
| 1005 | Warning | System Restore is not available: Windows Server, or turned off by policy |
| 1006 | Warning | A restore point is waiting for free space |
| 1007 | Information | Version 1.0 was found and removed |

```powershell
Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'RestorePointManager' } -MaxEvents 20
```

Events 1005 and 1006 are written once, when the condition begins, not in every check.

## Log

`%SystemRoot%\Logs\RestorePointManager\RestorePointManager.log`. When it reaches 1 MB it becomes `RestorePointManager.log.1`, so both never use more than 2 MB.

```powershell
Get-Content "$env:SystemRoot\Logs\RestorePointManager\RestorePointManager.log" -Tail 30 -Encoding utf8
```

It normally has only what happened: restore points created, skipped, deleted or failed, and changes of the policy. To see what every check decided, enable [Write a detailed log](Policy-Reference#write-a-detailed-log).

## Policy

```powershell
Get-ItemProperty HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager
```

`Enabled` must be 1. Nothing there? The profile did not reach the device yet, or the device is not in its group.

## Scheduled task

`\Jornada365\Restore Point Manager` in Task Scheduler. It runs as SYSTEM, 5 minutes after Windows starts and every 15 minutes. It is normal to see it running for some minutes before a scheduled time, because it is waiting for the exact moment.

## Values for scripts and inventory

`HKLM\SOFTWARE\Jornada365\RestorePointManager\State`. Times are in ISO 8601, with the time zone.

| Value | Meaning |
| --- | --- |
| `Health`, `LastResult`, `LastMessage`, `LastResultTime` | Health and last result, with its text and time |
| `LastRun` | Last check |
| `NextDue` | Next restore point. Missing when it depends on the next startup. |
| `LastCreatedName`, `LastCreatedTime`, `LastCreatedSequence` | Last restore point that it created |
| `ConsecutiveFailures`, `LastFailure` | Failures in a row, and the time of the last one. Missing when there are none. |
| `EngineVersion`, `InstalledVersion`, `InstalledAt` | Version that ran last, and version and time of the installation |

The other values are internal and may change. For scripts, `& $rpm status --json` is easier.
