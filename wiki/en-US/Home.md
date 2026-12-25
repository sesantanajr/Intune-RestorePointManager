**English** · [Português (Brasil)](Inicio)

![Restore Point Manager](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/assets/branding/hero-banner.png)

# Intune Restore Point Manager

Restore Point Manager creates **Windows restore points on a schedule**, on the devices that you manage with Microsoft Intune or Group Policy. When a driver, an update or a configuration breaks a device, there is a recent restore point to go back to.

You decide everything in **ADMX policies**: the name, the schedule, how much disk to use, how many restore points to keep and when not to create one. A small native program on each device reads the policies and does the work.

## Start here

1. [Requirements](Requirements): what the devices and the tenant need.
2. [**Intune deployment step by step**](Intune-Deployment-Step-by-Step): policies, profile, app and pilot, click by click.
3. [Policy reference](Policy-Reference): what each setting does.
4. [Verifying a device](Verifying-a-Device): how to know that it works.

Coming from version 1.0? Your profiles keep working. See [how to upgrade](Upgrade-and-Uninstall#from-version-10).

## Downloads

| File | Use it for |
| --- | --- |
| **[RestorePointManager-x64.intunewin](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-x64.intunewin)** | Intune Win32 app, for Intel and AMD devices |
| **[RestorePointManager-arm64.intunewin](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-arm64.intunewin)** | Intune Win32 app, for ARM devices |
| [RestorePointManager-x64.msi](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-x64.msi) · [RestorePointManager-arm64.msi](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-arm64.msi) | Other deployment tools, or a single device |
| [Intune-RestorePointManager.zip](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) | Everything: installers, ADMX and ADML policies, and scripts |

The other files, the hashes and the release notes are in the [latest release](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest).

## How it works

![The Intune profile writes the policy to the registry, the Win32 app installs a scheduled task, the task runs the engine, and the engine calls System Restore](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/architecture-en.png)

A scheduled task runs the engine 5 minutes after Windows starts and every 15 minutes. The engine reads the policy, creates a restore point if one is due, and exits. The [architecture](Architecture) page explains each part.

## What you can count on

- Nothing happens until the policy *Turn on scheduled restore points* is enabled.
- It only deletes restore points that it created. The ones of Windows Update, installers and other programs are never touched.
- It respects the Windows policy that turns System Restore off.
- It does not use the network and sends nothing anywhere.
- When something fails, the device says why, and [`diagnose`](Command-Line#diagnose) says how to fix it.

> A restore point is **not a backup**. It covers system files, drivers, programs and the registry, not the documents of the user.
