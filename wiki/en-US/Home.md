**English** · [Português (Brasil)](Inicio)

![Intune Restore Point Manager](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/assets/branding/hero-banner.png)

# Intune Restore Point Manager

Intune Restore Point Manager creates **Windows System Restore points on a schedule** on devices managed with Microsoft Intune (or Group Policy). Everything is configured through an **ADMX/ADML policy**: the restore point name with date and time, the frequency, System Protection, retention and the conditions. No third-party software is installed: a built-in Windows scheduled task runs the built-in Windows PowerShell and calls the native System Restore API.

The current version is 1.0.0 (see the [changelog](https://github.com/sesantanajr/Intune-RestorePointManager/blob/main/CHANGELOG.md)). MIT licensed, created for the [Jornada 365](https://jornada365.cloud) community. Not affiliated with Microsoft.

## What you get

| Feature | Details |
| --- | --- |
| Name with date and time | Template such as `Intune - {DATE} {TIME}` with your own date and time formats → `Intune - 2026-12-12 12:00` |
| Frequency | Every N hours, daily, weekly, monthly or at every startup, with catch-up when the device was off |
| System Protection | Turns it on for the Windows drive and sets the disk space limit (optional) |
| Retention | Keeps the last N restore points created by this solution; never deletes the ones made by Windows |
| Conditions | Waits for AC power on laptops; skips when another restore point is recent |
| Reporting | State in the registry, log file, Application events, Remediations detection output |

## Start here

1. [Requirements](Requirements): what the devices and the tenant need.
2. [**Intune deployment step by step**](Intune-Deployment-Step-by-Step): import the ADMX, create the profile, install the engine. Every step has a screenshot.
3. [Policy reference](Policy-Reference): what each setting does, its values and its registry value.
4. [Verifying a device](Verifying-a-Device): how to prove it works on a pilot device.

## How it works in one picture

![Architecture](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/architecture-en.png)

The profile writes the policy to `HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager`. A scheduled task runs the engine as SYSTEM five minutes after startup and every 15 minutes. The engine reads the policy, decides whether a restore point is due and creates it with the resolved name. See [Architecture](Architecture).

## Safety in one minute

* Without the policy enabled, the engine does nothing (`NotEnabled`).
* It never removes restore points created by Windows, by installers or by other tools: retention only touches the ones it created itself.
* It respects the Windows policy that turns System Restore off (`DisableSR`).
* The Windows 24-hour limit between restore points is lifted only during the engine's own call and restored right after.
* No network access, no downloads, no agent service: one script, one scheduled task, one registry key.
* A restore point is not a backup. It covers system files, drivers, programs and the registry, not user documents.
