**English** · [Português (Brasil)](Referencia-das-Politicas)

# Policy reference

The policies are in **Computer Configuration** > **Jornada 365** > **Restore Point Manager**. They write registry values in:

`HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager`

| Policy | Since | When not configured |
| --- | --- | --- |
| [Turn on scheduled restore points](#turn-on-scheduled-restore-points) | 1.0 | Off: nothing is created |
| [Restore point name](#restore-point-name) | 1.0 | `Intune - {DATE} {TIME}`, with `yyyy-MM-dd` and `HH:mm` |
| [Restore point frequency](#restore-point-frequency) | 1.0 | Daily at 12:00 |
| [Spread the restore points over a period](#spread-the-restore-points-over-a-period) | **2.0** | No delay |
| [Create a restore point now (on demand)](#create-a-restore-point-now-on-demand) | **2.0** | None |
| [Turn on System Protection on the Windows drive](#turn-on-system-protection-on-the-windows-drive) | 1.0 | System Protection is not changed |
| [Minimum free space on the Windows drive](#minimum-free-space-on-the-windows-drive) | **2.0** | No minimum |
| [Maximum number of restore points kept](#maximum-number-of-restore-points-kept) | 1.0 | No limit |
| [Maximum age of the restore points kept](#maximum-age-of-the-restore-points-kept) | **2.0** | No limit |
| [Conditions for creating restore points](#conditions-for-creating-restore-points) | 1.0 | No conditions |
| [Write a detailed log](#write-a-detailed-log) | **2.0** | Normal log |

Good to know:

- The policies marked 2.0 need version 2.0 of the app. Version 1.0 ignores them.
- A value that is not valid is replaced with the default, and [`status`](Command-Line#status) and the log say so.
- A change takes effect at the next check, up to 15 minutes after the policy arrives.

## Turn on scheduled restore points

The main switch.

| State | Effect |
| --- | --- |
| Enabled | The device creates restore points as the other policies say |
| Disabled or not configured | Restore Point Manager creates nothing and changes nothing. Windows keeps creating its own restore points. |

| Registry value | Type | Values |
| --- | --- | --- |
| `Enabled` | REG_DWORD | 1 = on, 0 = off |

## Restore point name

The name that *System Restore* (`rstrui.exe`) shows. [Restore point name](Restore-Point-Name) has the formats and examples.

| Field | Registry value | Type | Values | Default |
| --- | --- | --- | --- | --- |
| Name template | `NameTemplate` | REG_SZ | Text with `{DATE}`, `{TIME}`, `{COMPUTER}` and `{BUILD}` | `Intune - {DATE} {TIME}` |
| Date format | `DateFormat` | REG_SZ | .NET date format | `yyyy-MM-dd` |
| Time format | `TimeFormat` | REG_SZ | .NET time format | `HH:mm` |
| Type | `RestorePointType` | REG_DWORD | 12 = system settings change, 0 = application install | 12 |

The type is a label that Windows records. Keep *System settings change* unless one of your tools expects the other.

## Restore point frequency

[Frequency and schedule](Frequency-and-Schedule) explains each option, with examples.

| Field | Registry value | Type | Values | Used by |
| --- | --- | --- | --- | --- |
| Frequency | `Frequency` | REG_DWORD | 1 = every N hours, 2 = daily, 3 = weekly, 4 = monthly, 5 = at every startup | |
| Interval (hours) | `IntervalHours` | REG_DWORD | 1 to 720 | Every N hours |
| Time of day | `TimeOfDay` | REG_SZ | `HH:mm`, in the local time of the device | Daily, weekly, monthly |
| Day of the week | `DayOfWeek` | REG_DWORD | 0 = Sunday to 6 = Saturday | Weekly |
| Day of the month | `DayOfMonth` | REG_DWORD | 1 to 31; in shorter months, the last day | Monthly |
| Also create at every startup | `CreateAtStartup` | REG_DWORD | 1 = yes, 0 = no | All |

## Spread the restore points over a period

Without this policy, all devices create restore points at the same minute. That can be too much for virtual machines that share storage. With it, each device takes a number of minutes between 0 and the maximum, and always keeps it: with 12:00 and a maximum of 120, a device that took 37 creates its restore points at 12:37 every day.

It applies to the daily, weekly and monthly frequencies. It does not apply to *Every N hours*, to startups, to the first restore point of a device or to restore points on demand.

| Registry value | Type | Values |
| --- | --- | --- |
| `RandomDelayMinutes` | REG_DWORD | 0 to 720 |

## Create a restore point now (on demand)

Creates one more restore point, outside the schedule, on every device that receives the policy. Use it before a big change, such as a feature update or a new driver.

1. Type an identifier, for example `CHG-1042`, and save the profile.
2. Each device creates the restore point at its next check, up to 15 minutes after the policy arrives, and adds the identifier to the name: `Intune - 2026-12-24 15:10 [CHG-1042]`.
3. The device remembers the identifier, so it does this once. For another restore point, type another identifier.
4. When the change is over, set the policy to *Not configured*. Otherwise each new device creates this restore point too.

It ignores the battery condition and recent restore points, but it waits for the minimum free space. *Turn on scheduled restore points* must be enabled.

| Registry value | Type | Values |
| --- | --- | --- |
| `OnDemandId` | REG_SZ | Up to 64 characters |

## Turn on System Protection on the Windows drive

Windows only creates restore points when System Protection is on for the Windows drive. On many new devices it is off.

| State | Effect |
| --- | --- |
| Enabled | Before creating a restore point, the engine turns System Protection on if it is off (event 1004). It also limits the disk space of the restore points to *Maximum disk usage*, and corrects the limit when something changes it. 0 keeps the limit of Windows. |
| Disabled or not configured | System Protection is not changed. If it is off, the result is `Failed` and the message says why. |

| Registry value | Type | Values |
| --- | --- | --- |
| `EnsureSystemProtection` | REG_DWORD | 1 = turn on, 0 = do not change |
| `MaxStoragePercent` | REG_DWORD | 0 to 100, in % of the drive |

When the space is full, **Windows** deletes the oldest restore points, whoever created them. 5 to 10% is enough for most devices.

The Windows policy *Turn off System Restore* always wins: while it is enabled, the engine creates nothing and the result is `DisabledByWindowsPolicy`.

## Minimum free space on the Windows drive

Restore points are only created while the drive has at least this much free space. With less, the restore point waits (`WaitingForDiskSpace`) and is created when there is space again. Useful for devices with small drives.

| Registry value | Type | Values |
| --- | --- | --- |
| `MinFreeSpaceGB` | REG_DWORD | 0 to 500, 0 = no minimum |

## Maximum number of restore points kept

Keeps the newest restore points **created by Restore Point Manager** and deletes its older ones (event 1002). Restore points of Windows and of other programs do not count and are never deleted.

| Registry value | Type | Values |
| --- | --- | --- |
| `MaxRestorePoints` | REG_DWORD | 0 to 64, 0 = no limit |

## Maximum age of the restore points kept

Deletes the restore points **created by Restore Point Manager** that are older than this. The newest one is always kept, so that a device that was off for a long time does not lose its only restore point.

With both limits, a restore point that exceeds either one is deleted. More than 60 days is rarely useful: Windows 11 version 24H2 and later [may refuse to go back to older ones](https://learn.microsoft.com/windows/win32/sr/restoring-the-system).

| Registry value | Type | Values |
| --- | --- | --- |
| `MaxAgeDays` | REG_DWORD | 0 to 365, 0 = no limit |

## Conditions for creating restore points

| Field | Registry value | Type | Values | Effect |
| --- | --- | --- | --- | --- |
| Do not create on battery power | `SkipOnBattery` | REG_DWORD | 1 = yes, 0 = no | A restore point that is due waits until the device is plugged in (`WaitingForACPower`) |
| Skip if a restore point was created in the last N minutes | `SkipIfRecentMinutes` | REG_DWORD | 0 to 10080, 0 = never skip | If there is a newer restore point, from Windows Update for example, this one is skipped (`SkippedRecentRestorePoint`) until the next scheduled time |

## Write a detailed log

Also logs what each check decided and why. Turn it on only while you look into a problem. The [log](Verifying-a-Device#log) never uses more than 2 MB.

| Registry value | Type | Values |
| --- | --- | --- |
| `VerboseLog` | REG_DWORD | 1 = detailed, 0 = normal |
