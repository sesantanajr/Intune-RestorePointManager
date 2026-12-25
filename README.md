<p align="center">
  <img src="assets/branding/hero-banner.png" alt="Restore Point Manager: scheduled Windows restore points, configured by policy in Intune or Group Policy" width="100%">
</p>

<p align="center">
  <b>English</b> · <a href="README.pt-BR.md">Português (Brasil)</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/sesantanajr/Intune-RestorePointManager?label=release&color=0D9488"></a>
  <a href="https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <img alt="Windows 10 and 11, x64 and ARM64" src="https://img.shields.io/badge/Windows%2010%20%7C%2011-x64%20%7C%20ARM64-0B5F73">
  <img alt="Written in Rust" src="https://img.shields.io/badge/engine-Rust-0B1F33">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-5B7083"></a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip"><img src="assets/branding/download-button.png" alt="Download the latest release" width="380"></a>
  <br>
  <sub><a href="#downloads">All downloads</a> · <a href="#deploy-with-intune">Deploy with Intune</a> · <a href="https://github.com/sesantanajr/Intune-RestorePointManager/wiki">Wiki</a> · <a href="CHANGELOG.md">What changed</a></sub>
</p>

**Intune Restore Point Manager** creates Windows restore points on a schedule, on the devices that you manage with Microsoft Intune or Group Policy. When a driver, an update or a configuration breaks a device, there is a recent restore point to go back to.

You decide everything in **ADMX policies**: the name, the schedule, how much disk to use, how many restore points to keep and when not to create one. A small native program on the device reads the policies and does the work.

## Downloads

| File | Use it for |
| --- | --- |
| **[RestorePointManager-x64.intunewin](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-x64.intunewin)** | Intune Win32 app, for Intel and AMD devices |
| **[RestorePointManager-arm64.intunewin](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-arm64.intunewin)** | Intune Win32 app, for ARM devices |
| [RestorePointManager-x64.msi](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-x64.msi) · [RestorePointManager-arm64.msi](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-arm64.msi) | Other deployment tools, or a single device |
| [Intune-RestorePointManager.zip](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) | Everything in one file: installers, **ADMX and ADML policies**, and scripts |
| [Install-RestorePointManager.ps1](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Install-RestorePointManager.ps1) | Intune platform script or Remediation that downloads and installs the MSI |
| [SHA256SUMS.txt](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/SHA256SUMS.txt) | Hashes of the files above |

> [!NOTE]
> The program is not signed with a code-signing certificate. The wiki explains [how to check that a file is genuine](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Security-Model#check-that-a-file-is-genuine) and [what to do on devices with App Control or attack surface reduction rules](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Security-Model#the-program-is-not-signed).

## Deploy with Intune

The [step-by-step manual](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Intune-Deployment-Step-by-Step) has every click. In short:

1. **Import the policies.** **Devices** > **Configuration** > **Import ADMX**: `policies/RestorePointManager.admx` with `policies/en-US/RestorePointManager.adml`, both from the zip.
2. **Create the profile.** **Create** > **New policy** > *Windows 10 and later* > *Templates* > **Imported Administrative templates**. Enable the policies that you want and assign the profile to a pilot group.
3. **Add the app.** **Apps** > **All apps** > **Create** > **Windows app (Win32)**: `RestorePointManager-x64.intunewin`, required, to the same group. As the detection rule, use the version of the file `C:\Program Files\Jornada365\RestorePointManager\RestorePointManager.exe`, greater than or equal to `2.0.0`.
4. **Check a device**, in an elevated prompt:

```text
> "C:\Program Files\Jornada365\RestorePointManager\RestorePointManager.exe" status

Restore Point Manager 2.0.0

Health              Healthy
Policy              every day at 12:00
Last restore point  Intune - 2026-12-24 12:00 (2026-12-24 12:00:01)
Next restore point  2026-12-25 12:00:00
Last result         Created (2026-12-24 12:00:09)
                    Restore point "Intune - 2026-12-24 12:00" created (sequence 12).
Last check          2026-12-24 14:30:00
Created here        8 restore points still on this device
Windows             Windows 11 Enterprise 25H2 (26200.10251)
```

Something is not right? `RestorePointManager.exe diagnose` finds the problem and says how to fix it.

Using Group Policy or another tool? See [Group Policy deployment](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Group-Policy-Deployment) and [other ways to install](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Engine-Deployment-Options). Coming from version 1.0? Your profiles keep working: see [how to upgrade](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Upgrade-and-Uninstall#from-version-10).

## The policies

**Computer Configuration** > **Jornada 365** > **Restore Point Manager**. Only the first one is required.

| Policy | What it does | When not configured |
| --- | --- | --- |
| **Turn on scheduled restore points** | Main switch | Nothing is created |
| **Restore point name** | Text with date, time, device name and Windows build | `Intune - 2026-12-24 12:00` |
| **Restore point frequency** | Every N hours, daily, weekly, monthly or at every startup | Daily at 12:00 |
| **Spread the restore points over a period** `2.0` | Gives each device its own minute, for example on virtual machines that share storage | No delay |
| **Create a restore point now (on demand)** `2.0` | One extra restore point on all devices, before a big change | None |
| **Turn on System Protection on the Windows drive** | Turns it on when it is off, and limits its disk usage | Not changed |
| **Minimum free space on the Windows drive** `2.0` | Waits while the drive has less than this | No minimum |
| **Maximum number of restore points kept** | Deletes the older ones that it created | No limit |
| **Maximum age of the restore points kept** `2.0` | The same, by age | No limit |
| **Conditions for creating restore points** | Waits for AC power; skips when there is a recent restore point | No conditions |
| **Write a detailed log** `2.0` | Logs what each check decided, and why | Normal log |

Registry values and details: [policy reference](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Policy-Reference). Ready combinations for offices, laptops, labs and kiosks: [reference profiles](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Reference-Profiles).

## How it works

<p align="center"><img src="docs/images/diagrams/architecture-en.png" alt="The Intune profile writes the policy to the registry, the Win32 app installs a scheduled task, the task runs the engine, and the engine calls System Restore" width="92%"></p>

A scheduled task runs the engine 5 minutes after Windows starts and every 15 minutes. The engine reads the policy, decides, and exits: nothing stays in memory. When a restore point is due before the next check, it waits, so 12:00 means 12:00.

- **It only deletes what it created.** Restore points of Windows Update, installers and other programs are never touched.
- **It leaves Windows as it was.** Windows ignores a second restore point within 24 hours. The engine lifts that limit only while it creates its own, and repairs it if the device is turned off in that moment.
- **It works offline.** It does not use the network and sends nothing anywhere.
- **It reports.** Health and results in the registry, events in the Application log, and one line per device in Intune Remediations.

<details>
<summary><b>What the engine decides in each check</b></summary>

<p align="center"><img src="docs/images/diagrams/decision-flow-en.png" alt="Decision flow of the engine" width="80%"></p>

</details>

## Why version 2.0 is written in Rust

Version 1.0 was a PowerShell script that started every 15 minutes, almost always to find out that there was nothing to do. We compared improving it with rewriting it, and the rewrite won:

| | 1.0, PowerShell | 2.0, Rust |
| --- | --- | --- |
| One check with nothing to do | 762 ms and 118 MB of memory | **15 ms and 9 MB** |
| Devices with an `AllSigned` policy or Constrained Language Mode | Did not work | Works |
| Where the program is | `ProgramData`, where a standard user could get in the way | `Program Files`, which only administrators can change |
| Installation | Script | MSI and `.intunewin`, with repair, upgrade and clean removal |
| Is the restore point really there? | Looked once, too early, and could create one every 15 minutes | Waits until Windows shows it |

Both were measured on the same device with Windows 11 25H2. [Why Rust](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Why-Rust) has the comparison with C# and C++, and what the choice costs.

## Documentation

| Page | |
| --- | --- |
| [Intune deployment step by step](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Intune-Deployment-Step-by-Step) | Policies, profile, app and pilot, click by click |
| [Policy reference](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Policy-Reference) | Every setting, value and registry name |
| [Verifying a device](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Verifying-a-Device) | Status, results, log and events |
| [Troubleshooting](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Troubleshooting) | Symptoms, causes and fixes |
| [Command line](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Command-Line) | Commands, exit codes and JSON |
| [Upgrade and uninstall](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Upgrade-and-Uninstall) | From 1.0, to newer versions, and removal |
| [Security model](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Security-Model) | Permissions, file checks and limits |

## Requirements and limits

- Windows 10 version 1809 or later, or Windows 11, on x64 or ARM64. Windows Server has no System Restore.
- A restore point is **not a backup**: it covers system files, drivers, programs and the registry, not the documents of the user.
- Start with a pilot group. The [known limitations](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Known-Limitations) say what was tested, and where.

## Contributing and license

Problems and ideas: [issues](https://github.com/sesantanajr/Intune-RestorePointManager/issues). To build and test the code, see [CONTRIBUTING](CONTRIBUTING.md). To report a security problem, see [SECURITY](SECURITY.md).

[MIT](LICENSE) · Sérgio Sant'Ana Júnior · Made for the [Jornada 365](https://jornada365.cloud) community. Not affiliated with Microsoft.
