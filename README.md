<p align="center">
  <img src="assets/branding/hero-banner.png" alt="Intune Restore Point Manager: scheduled Windows restore points configured only by an ADMX policy in Microsoft Intune" width="100%">
</p>

<p align="center">
  <b>English</b> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="https://github.com/sesantanajr/Intune-RestorePointManager/wiki"><b>Wiki</b></a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0B5F73">
  <img alt="Windows PowerShell 5.1" src="https://img.shields.io/badge/PowerShell-5.1-14B8A6">
  <img alt="Microsoft Intune" src="https://img.shields.io/badge/Microsoft%20Intune-ADMX-0B1F33">
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip"><img src="assets/branding/download-button.png" alt="Download the latest release" width="380"></a>
  <br>
  <sub>One zip with the ADMX, the ADMLs (English, Portuguese and the Intune Portuguese UI) and the install, detection and uninstall scripts. <a href="https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest">Release notes and SHA-256</a>.</sub>
</p>

**Intune Restore Point Manager** creates Windows System Restore points on a schedule on devices managed with Microsoft Intune or Group Policy. You configure everything in an **ADMX/ADML policy**: the restore point name with date and time, how often, System Protection, retention and conditions. **No third-party software**: a built-in scheduled task runs the built-in Windows PowerShell and calls the native System Restore API.

| | |
| --- | --- |
| 🕒 **Name with date and time** | `Intune - {DATE} {TIME}` with your own formats → `Intune - 2026-12-12 12:00` |
| 🔁 **Frequency** | Every N hours, daily, weekly, monthly or at every startup, with catch-up after the device was off |
| 🛡️ **System Protection** | Turns it on for the Windows drive and sets the disk limit |
| 🧹 **Retention** | Keeps the last N restore points it created; never deletes the ones Windows made |
| 🔋 **Conditions** | Waits for AC power; skips when another restore point is recent |
| 📊 **Reporting** | Registry state, log, Application events, Remediations detection output |

## Quick start

> Full manual with a screenshot for every click: **[Intune deployment step by step](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Intune-Deployment-Step-by-Step)**.

**0. Download** the [zip of the latest release](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) and extract it.

**1. Import the ADMX.** **Devices** > **Configuration** > **Import ADMX** > **Import**: `policies/RestorePointManager.admx` plus `policies/en-US/RestorePointManager.adml` (or `policies/intune-pt-BR/RestorePointManager.adml` for a Portuguese UI). Wait for **Available**.

<p align="center"><img src="docs/images/intune/03-admx-imported-available.png" alt="Imported ADMX with status Available" width="88%"></p>

**2. Create the profile.** **Create** > **New policy** > *Windows 10 and later* > *Templates* > **Imported Administrative templates**. Under **Computer Configuration** > **Jornada 365** > **Restore Point Manager**, enable the six settings:

<p align="center"><img src="docs/images/intune/14-profile-all-enabled.png" alt="The six Restore Point Manager settings enabled" width="88%"></p>

| Setting | Example |
| --- | --- |
| Turn on scheduled restore points | **Enabled** (required) |
| Restore point name | `Intune - {DATE} {TIME}`, date `yyyy-MM-dd`, time `HH:mm` |
| Restore point frequency | Daily at `12:00` |
| Turn on System Protection on the Windows drive | Enabled, `10` % |
| Maximum number of restore points kept | `10` |
| Conditions for creating restore points | Not on battery; skip if one exists from the last `60` min |

**3. Install the engine.** **Scripts and remediations** > **Platform scripts** > **Add**: `scripts/Install-RestorePointManager.ps1`, logged-on credentials **No**, signature check **No**, 64-bit **Yes**. Or use [Remediations](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Engine-Deployment-Options) to self-repair and report.

<p align="center"><img src="docs/images/intune/20-script-settings.png" alt="Platform script settings" width="88%"></p>

**4. Check a pilot device.** After the next sync, `Get-ComputerRestorePoint` lists `Intune - 2026-12-12 12:00`, and `HKLM\SOFTWARE\Jornada365\RestorePointManager\State` shows `LastResult = Created`.

## How it works

<p align="center"><img src="docs/images/diagrams/architecture-en.png" alt="Architecture: Intune profile writes the policy, a scheduled task runs the engine, the engine creates the restore point" width="92%"></p>

Windows has no registry value that creates restore points on a schedule with a custom name; the registry only stores settings. So the profile writes the policy to `HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager`, and a built-in scheduled task (`\Jornada365\RestorePointManager`, as SYSTEM, 5 minutes after startup and every 15 minutes) runs the engine that reads it. The task has no settings of its own: change the policy in Intune and the next check follows it.

<details>
<summary><b>What the engine decides at every check</b></summary>

<p align="center"><img src="docs/images/diagrams/decision-flow-en.png" alt="Decision flow of the engine" width="88%"></p>

Windows skips a new restore point when another one is less than 24 hours old (`SystemRestorePointCreationFrequency`). The engine lifts that limit only during its own call and restores it right after, so Windows Update and installers keep the default behavior.
</details>

## Documentation

| | |
| --- | --- |
| 🚀 [Intune deployment step by step](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Intune-Deployment-Step-by-Step) | Import, profile, engine and pilot, with 21 screenshots |
| ⚙️ [Policy reference](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Policy-Reference) | What every setting does, its values and registry value |
| 🏷️ [Restore point name](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Restore-Point-Name) | Placeholders, date and time formats, examples |
| 📅 [Frequency and schedule](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Frequency-and-Schedule) | Each frequency, catch-up, precision |
| 🧩 [Reference profiles](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Reference-Profiles) | Ready combinations for offices, laptops, IT, kiosks |
| 🔎 [Verifying a device](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Verifying-a-Device) | State, log, events and results |
| 🛠️ [Troubleshooting](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Troubleshooting) | Symptoms, causes and fixes |
| 🔐 [Security model](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Security-Model) | Identity, ACLs, integrity, limits |

## Contents

| Path | Purpose |
| --- | --- |
| `policies/RestorePointManager.admx` | Policy definitions (self-contained, no `Windows.admx` dependency) |
| `policies/en-US/RestorePointManager.adml` | English strings (Intune and Group Policy) |
| `policies/pt-BR/RestorePointManager.adml` | Portuguese strings (Group Policy Central Store) |
| `policies/intune-pt-BR/RestorePointManager.adml` | Same pt-BR ADML, to upload to Intune for a Portuguese UI |
| `scripts/Install-RestorePointManager.ps1` | Installs or updates the engine (platform script or remediation) |
| `scripts/Detect-RestorePointManager.ps1` | Remediations detection script, also a status report |
| `scripts/Uninstall-RestorePointManager.ps1` | Removes the engine (keeps existing restore points) |
| `src/` | Engine and template sources; `python3 tools/build.py` generates `scripts/` |
| `wiki/` | Wiki source (English and Portuguese) |

## Requirements and limits

* Windows 10 1809 or later and Windows 11 client editions. System Restore does not exist on Windows Server.
* Up to 15 minutes of delay after the scheduled time; schedule in the device's local time.
* A restore point is **not a backup**: it covers system files, drivers, programs and the registry, not user files.
* Validated in CI on Windows Server 2025 (install, ACL, task, detection, uninstall, schedule and naming logic) and by a real ADMX import in Intune. Restore point creation needs a Windows 10/11 client: start with a pilot group.

More in [Known limitations](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Known-Limitations).

## Development

```bash
python3 tools/build.py --check && python3 -m unittest discover -s tests -v
python3 tools/check_links.py
```

See [Building from source](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Building-from-Source).

## License

[MIT](LICENSE) · Sérgio Sant'Ana Júnior. Created for the [Jornada 365](https://jornada365.cloud) community. Not affiliated with Microsoft.
