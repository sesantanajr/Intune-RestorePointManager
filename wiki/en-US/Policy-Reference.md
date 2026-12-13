**English** · [Português (Brasil)](Referencia-das-Politicas)

# Policy reference

All six policies are **computer** policies under **Computer Configuration** > **Jornada 365** > **Restore Point Manager** (Portuguese UI: **Jornada 365** > **Pontos de Restauração**). They write to:

`HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager`

Supported on Windows 10 version 1809 or later and Windows 11, client editions. Invalid values (out of range, unknown format) fall back to the default and are reported as a warning in the [log](Verifying-a-Device#log).

| # | Policy | Required | Default when not configured |
| --- | --- | --- | --- |
| 1 | [Turn on scheduled restore points](#1-turn-on-scheduled-restore-points) | **Yes** | Off: nothing is created |
| 2 | [Restore point name](#2-restore-point-name) | No | `Intune - {DATE} {TIME}`, `yyyy-MM-dd`, `HH:mm`, system settings change |
| 3 | [Restore point frequency](#3-restore-point-frequency) | No | Daily at 12:00 |
| 4 | [Turn on System Protection on the Windows drive](#4-turn-on-system-protection-on-the-windows-drive) | Recommended | System Protection not changed |
| 5 | [Maximum number of restore points kept](#5-maximum-number-of-restore-points-kept) | No | No limit (Windows still deletes the oldest when the space is full) |
| 6 | [Conditions for creating restore points](#6-conditions-for-creating-restore-points) | No | Create on battery too; never skip |

## 1. Turn on scheduled restore points

The master switch.

| State | Effect |
| --- | --- |
| Enabled | Restore points are created according to the other policies. |
| Disabled / Not configured | This solution creates nothing (`LastResult = NotEnabled`). Restore points made by Windows itself (updates, drivers, installers) are not affected. |

| Registry value | Type | Values |
| --- | --- | --- |
| `Enabled` | REG_DWORD | 1 = on, 0 = off |

![Turn on scheduled restore points](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/07-setting-enable.png)

## 2. Restore point name

Defines the description shown in *System Restore* (`rstrui.exe`) and in `Get-ComputerRestorePoint`.

| Field | Registry value | Type | Limits | Default |
| --- | --- | --- | --- | --- |
| Name template | `NameTemplate` | REG_SZ | up to 200 characters | `Intune - {DATE} {TIME}` |
| Date format | `DateFormat` | REG_SZ | up to 40 characters | `yyyy-MM-dd` |
| Time format | `TimeFormat` | REG_SZ | up to 40 characters | `HH:mm` |
| Type | `RestorePointType` | REG_DWORD | 12 or 0 | 12 |

* **Placeholders**: `{DATE}`/`{DATA}`, `{TIME}`/`{HORA}`, `{COMPUTER}`/`{COMPUTADOR}` (case-insensitive).
* If the template has no date or time placeholder, date and time are **appended**, so every name stays unique.
* **Type**: *System settings change* (12, `MODIFY_SETTINGS`) is the recommended neutral type. *Application install* (0, `APPLICATION_INSTALL`) only changes the label Windows shows.
* The final name is limited to 200 characters; control characters are removed and repeated spaces collapsed.

Details and examples: [Restore point name](Restore-Point-Name).

![Restore point name](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/08-setting-name.png)

## 3. Restore point frequency

| Field | Registry value | Type | Values | Used when |
| --- | --- | --- | --- | --- |
| Frequency | `Frequency` | REG_DWORD | 1 every N hours, 2 daily, 3 weekly, 4 monthly, 5 at every startup | always |
| Interval (hours) | `IntervalHours` | REG_DWORD | 1-720 | every N hours |
| Time of day | `TimeOfDay` | REG_SZ | `HH:mm`, 24 h, device local time | daily, weekly, monthly |
| Day of the week | `DayOfWeek` | REG_DWORD | 0 Sunday ... 6 Saturday | weekly |
| Day of the month | `DayOfMonth` | REG_DWORD | 1-31 (last day in shorter months) | monthly |
| Also create at every startup | `CreateAtStartup` | REG_DWORD | 0/1 | any frequency |

How each frequency behaves, catch-up and precision: [Frequency and schedule](Frequency-and-Schedule).

![Frequency options](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/09-setting-frequency-options.png)

## 4. Turn on System Protection on the Windows drive

Windows can only create restore points when System Protection is on for the drive. Many new devices ship with it off.

| State | Effect |
| --- | --- |
| Enabled | Before each restore point the engine runs `Enable-ComputerRestore` on the Windows drive. After a restore point is created, if *Maximum disk usage* is 1-100, it sets the shadow storage limit with `vssadmin resize shadowstorage` to that percentage of the drive (once per value; changing the value applies it again). 0 keeps the current limit. |
| Disabled / Not configured | System Protection is not changed. If it is off, every attempt fails (`LastResult = Failed`, message mentions `SystemProtectionOff`). |

| Registry value | Type | Values |
| --- | --- | --- |
| `EnsureSystemProtection` | REG_DWORD | 1 = turn on |
| `MaxStoragePercent` | REG_DWORD | 0-100 (0 = do not change) |

> When the space is full, **Windows** deletes the oldest restore points (any origin) to make room. Typical values: 5-10 %.

![System Protection](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/11-setting-system-protection.png)

## 5. Maximum number of restore points kept

| State | Effect |
| --- | --- |
| Enabled, 1-64 | After each new restore point, the oldest ones **created by this solution** beyond the limit are deleted (event 1002). Restore points from Windows Update, installers or other tools are never deleted and do not count. |
| Enabled, 0 / Not configured | No limit; only Windows deletes restore points when the space is full. |

| Registry value | Type | Values |
| --- | --- | --- |
| `MaxRestorePoints` | REG_DWORD | 0-64 |

The engine identifies its own restore points by sequence number (`OwnedSequences` in the [state key](Verifying-a-Device#3-state)), not by name, so renaming the template does not orphan old ones.

![Retention](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/12-setting-retention.png)

## 6. Conditions for creating restore points

| Field | Registry value | Type | Values | Effect |
| --- | --- | --- | --- | --- |
| Do not create on battery power | `SkipOnBattery` | REG_DWORD | 0/1 | On a laptop running on battery, a due restore point waits (`WaitingForACPower`) and is created at the first check after the charger is connected. |
| Skip if a restore point was created in the last N minutes | `SkipIfRecentMinutes` | REG_DWORD | 0-10080 (7 days) | If **any** restore point (for example one from Windows Update) is newer than N minutes, this one is skipped (event 1003) and the schedule counts as met. 0 = never skip. |

![Conditions](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/13-setting-conditions.png)

## Ready-made combinations

See [Reference profiles](Reference-Profiles) for suggested combinations (standard daily, laptops, kiosks, before monthly patching).
