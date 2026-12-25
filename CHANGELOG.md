# Changelog

Versions follow [Semantic Versioning](https://semver.org/).

## [2.0.0] - 2026-12-25

The engine is now a native Windows program written in Rust, with real installers for x64 and ARM64 devices. Profiles and GPOs made with version 1.0 keep working as they are, and there are five new policies.

**Update every device that has version 1.0.** This version closes a security hole in how 1.0 was installed, and fixes a bug that made 1.0 create a restore point every 15 minutes. Read [how to upgrade from 1.0](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Upgrade-and-Uninstall#from-version-10) first.

Em português: [o que é](https://github.com/sesantanajr/Intune-RestorePointManager/blob/main/README.pt-BR.md) e [como atualizar a partir da 1.0](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Atualizacao-e-Desinstalacao#a-partir-da-versão-10).

| Download | For |
| --- | --- |
| [RestorePointManager-x64.intunewin](https://github.com/sesantanajr/Intune-RestorePointManager/releases/download/v2.0.0/RestorePointManager-x64.intunewin) · [RestorePointManager-arm64.intunewin](https://github.com/sesantanajr/Intune-RestorePointManager/releases/download/v2.0.0/RestorePointManager-arm64.intunewin) | Intune, as a Win32 app (recommended) |
| [RestorePointManager-x64.msi](https://github.com/sesantanajr/Intune-RestorePointManager/releases/download/v2.0.0/RestorePointManager-x64.msi) · [RestorePointManager-arm64.msi](https://github.com/sesantanajr/Intune-RestorePointManager/releases/download/v2.0.0/RestorePointManager-arm64.msi) | Any other deployment tool, or one device |
| [Intune-RestorePointManager.zip](https://github.com/sesantanajr/Intune-RestorePointManager/releases/download/v2.0.0/Intune-RestorePointManager.zip) | Everything: installers, policies and scripts |
| [Install-RestorePointManager.ps1](https://github.com/sesantanajr/Intune-RestorePointManager/releases/download/v2.0.0/Install-RestorePointManager.ps1) | Intune platform script or Remediation, when Win32 apps are not an option |

### Security

- **Local privilege escalation in 1.0.0.** Version 1.0 protected its own folder in `%ProgramData%`, but not the folder above it. A standard user who had created that folder before the installation could replace the engine, which runs as SYSTEM. Version 2.0 is installed in `C:\Program Files`, where only administrators can write, and removes the old folder and the old task.
- A standard user could keep the 1.0 engine from ever running by holding its global mutex. The lock is now a file that only administrators can open.
- Every file of the release has a [build attestation](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Security-Model#check-that-a-file-is-genuine), and `SHA256SUMS.txt` has the hashes.

### Added

- **Native engine.** One small program, without PowerShell or .NET. A check takes about 15 milliseconds instead of 760. It works on devices with an `AllSigned` execution policy or Constrained Language Mode, which stopped version 1.0.
- **Installers.** MSI and `.intunewin` for x64 and ARM64: silent, with repair, upgrade and clean removal. They replace version 1.0 and take over its schedule and its restore points.
- **Five policies**: *Spread the restore points over a period*, *Create a restore point now (on demand)*, *Minimum free space on the Windows drive*, *Maximum age of the restore points kept* and *Write a detailed log*. The name accepts the new placeholder `{BUILD}`.
- `policies/extras`: only the five new policies, for tenants that already imported the 1.0 ADMX and do not want to recreate their profiles.
- **Commands** for support: `status`, `diagnose` (finds the problem and says how to fix it), `list`, `create` and `detect`, with JSON output.
- Results `NotSupported` and `WaitingForDiskSpace`, a `Health` value for reports and the events 1004 to 1007.

### Changed

- Restore points are created at the exact time. Version 1.0 was up to 15 minutes late.
- After a start of Windows the engine waits 5 minutes, so that it does not slow down the sign-in.
- A start with Fast Startup counts as a startup. Version 1.0 only saw restarts.
- After a failure the engine waits 15 minutes, then 30, up to 6 hours. Version 1.0 tried again, and logged an error, every 15 minutes.
- Before it creates or deletes a restore point, the engine looks for its own ones that it lost track of, and recognizes them by their names. It loses track when the device is turned off in the middle of a creation, when Windows is slow, or when someone goes back to a restore point. If the one that is due is already there, it does not create another.
- After someone goes back to a restore point, the engine deletes nothing during about 10 hours of use, and does not lower the limit of disk usage, because with less space Windows deletes the oldest restore points. The policy in the registry is as old as that restore point until Intune or Group Policy sends the current one.
- New limits of number, age and disk usage apply at the next check, also while a restore point waits for power or free space, and the disk usage is corrected when something changes it. Version 1.0 only applied its limits after it created a restore point.
- The program is in `C:\Program Files\Jornada365\RestorePointManager`, the log in `%SystemRoot%\Logs\RestorePointManager`, and the task is called `\Jornada365\Restore Point Manager`.
- `Install-RestorePointManager.ps1` downloads the MSI of this version, checks its hash and installs it.
- The Intune import uses `policies/pt-BR` for a portal in Portuguese. The copy in `policies/intune-pt-BR` is gone.
- All policy descriptions were rewritten, in both languages.

### Fixed

- **A restore point every 15 minutes.** Windows shows a new restore point only a second or two after it creates it. Version 1.0 looked for it once, too early. On the Windows 11 25H2 device of our tests it always reported a failure and created another restore point in the next check. Version 2.0 waits until Windows shows it. It also recognizes the restore points that 1.0 left behind, by their names, so your limits apply to them.
- Retention could delete a restore point of another program, because it only compared sequence numbers, which Windows can reuse.
- `SystemRestorePointCreationFrequency`, the 24-hour limit of Windows, stayed at 0 when the device was turned off while a restore point was being created, and after someone went back to a restore point of version 1.0. Now the next run puts the original value back, and the first run of version 2.0 removes a 0 that version 1.0 left behind.
- *Do not create on battery power* missed some battery states.
- *Skip if a restore point was created in the last N minutes* skipped forever when a restore point had a date in the future.
- `LastResult` lost the last real result at the next check, and invalid policy values filled the log at every check.
- The end of the system change was never reported to Windows.
- Windows Server was reported as a failure.

## [1.0.0] - 2026-12-12

First version.

- `RestorePointManager.admx` with en-US and pt-BR ADML: on/off, name with date and time, frequency, System Protection and disk limit, retention, and conditions.
- Engine in PowerShell, run by a scheduled task as SYSTEM.
- Install, detection and uninstall scripts for Intune.
- Documentation in English and Portuguese, published on 2026-12-13 together with the first release package.

[2.0.0]: https://github.com/sesantanajr/Intune-RestorePointManager/releases/tag/v2.0.0
[1.0.0]: https://github.com/sesantanajr/Intune-RestorePointManager/releases/tag/v1.0.0
