**English** · [Português (Brasil)](Arquitetura)

# Architecture

![Architecture](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/architecture-en.png)

## Components

| Component | Where | Role |
| --- | --- | --- |
| ADMX/ADML | Intune *Imported Administrative templates* or Group Policy Central Store | Defines six machine policies under **Jornada 365** > **Restore Point Manager** |
| Policy key | `HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager` | The **only** configuration source. Written by Intune (Policy CSP) or Group Policy |
| Engine | `%ProgramData%\Jornada365\RestorePointManager\RestorePointManager.ps1` | Reads the policy, decides, creates the restore point, applies retention |
| Scheduled task | `\Jornada365\RestorePointManager` | Runs the engine as `SYSTEM`, 5 minutes after startup and every 15 minutes |
| State key | `HKLM\SOFTWARE\Jornada365\RestorePointManager\State` | Last run, last result, last restore point, owned restore points |
| Log | `%ProgramData%\Jornada365\RestorePointManager\Logs\RestorePointManager.log` | Rotated at 1 MB (one `.1` copy kept) |
| Events | Application log, source `RestorePointManager` | 1000 created, 1001 failed, 1002 removed by retention, 1003 skipped |

## Why a scheduled task?

Windows has no registry value that creates restore points on a schedule with a custom name: the registry only stores settings. Something has to read the policy and call the System Restore API. The most native way is a built-in scheduled task that runs the built-in Windows PowerShell 5.1. The task has no settings of its own: change the policy in Intune and the next check (at most 15 minutes after the policy reaches the device) follows it.

## What the engine decides every 15 minutes

![Decision flow](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/decision-flow-en.png)

1. **Policy enabled?** Otherwise `NotEnabled`, nothing else happens.
2. **System Restore turned off by Windows policy** (`DisableSR`)? Then `DisabledByWindowsPolicy`.
3. **Due?** See [Frequency and schedule](Frequency-and-Schedule). Otherwise `NotDue`.
4. **On battery** with *Do not create on battery power*? Then `WaitingForACPower`; it tries again 15 minutes later.
5. **Another restore point** (from anyone) in the last N minutes? Then `SkippedRecentRestorePoint` and the schedule counts as met.
6. Turns **System Protection** on and sets the disk limit, when the policy asks for it.
7. **Creates** the restore point with `SystemRestore.CreateRestorePoint` (WMI `root/default`), event type 100 (begin system change), with the type from the policy (12 or 0).
8. **Verifies** that a new restore point with that exact description exists. If not, `Failed` (event 1001).
9. Records it as owned, applies **retention** (event 1002 for each removal) and writes `Created` (event 1000).

## The Windows 24-hour limit

By default Windows silently skips a new restore point when another one is less than 24 hours old (`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore\SystemRestorePointCreationFrequency`, 1440 minutes when absent). That would break any schedule shorter than a day. The engine sets the value to `0` only during its own call and restores the original value (or deletes it, if it did not exist) right after, so Windows Update and installers keep the default behavior.

## Concurrency

The engine takes a global mutex (`Global\Jornada365.RestorePointManager`). The task is set to *Do not start a new instance*, with a one-hour execution limit. Two runs never create two restore points at once.
