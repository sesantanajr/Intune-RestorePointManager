**English** · [Português (Brasil)](Opcoes-de-Instalacao-do-Motor)

# Engine deployment options

The profile only writes the policy. The **engine** (one PowerShell script plus one scheduled task) must be installed once per device. Pick one of the two options; both use the same `Install-RestorePointManager.ps1`.

| | Platform script | Remediations |
| --- | --- | --- |
| License | Any Intune license | Windows Enterprise E3/E5 (or equivalent) and *Windows license verification* on |
| Runs | Once per script version (again when you upload a new file) | On a schedule (for example daily) |
| Self-repair | No: if someone deletes the task, it stays deleted | Yes: detection reinstalls when the engine is missing, modified, outdated or disabled |
| Reporting | Script status per device | *Pre-remediation detection output* column with the last result and last restore point |
| Recommended for | Every tenant, simplest | Tenants with Remediations, large fleets |

## Option A. Platform script

**Devices** > **Scripts and remediations** > **Platform scripts** > **Add** > **Windows 10 and later**:

| Setting | Value |
| --- | --- |
| Script location | `scripts/Install-RestorePointManager.ps1` |
| Run this script using the logged on credentials | **No** |
| Enforce script signature check | **No** (or **Yes** if you sign the script) |
| Run script in 64 bit PowerShell Host | **Yes** |

![Platform script settings](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/20-script-settings.png)

Step-by-step screenshots: [Intune deployment step by step, part 3](Intune-Deployment-Step-by-Step#part-3-install-the-engine-with-a-platform-script).

## Option B. Remediations

**Devices** > **Scripts and remediations** > **Remediations** > **Create**:

| Setting | Value |
| --- | --- |
| Detection script file | `scripts/Detect-RestorePointManager.ps1` |
| Remediation script file | `scripts/Install-RestorePointManager.ps1` |
| Run this script using the logged-on credentials | **No** |
| Enforce script signature check | **No** |
| Run script in 64-bit PowerShell | **Yes** |
| Schedule (assignment) | Daily |

### Detection output

| Output | Exit | Meaning |
| --- | --- | --- |
| `OK 1.0.0 \| Result: Created \| Last run: ... \| Last restore point: Intune - 2026-12-12 12:00` | 0 | Installed and current; the line doubles as a status report |
| `NotInstalled: engine file missing` | 1 | Remediation installs it |
| `Outdated: engine x differs from y` | 1 | Engine modified or from another version; remediation reinstalls it |
| `NotInstalled: scheduled task ... missing` / `Disabled: ...` | 1 | Remediation re-registers the task |
| `DetectionError: ...` | 1 | Unexpected error; see the message |

In Intune, add the **Pre-remediation detection output** column to the device status to see the last result of every device.

![Remediations prerequisite banner](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/18-remediations-license-prereq.png)

*If this banner appears, Remediations are not available in the tenant: use option A.*

## What the installer does

1. Relaunches itself in 64-bit PowerShell when started from a 32-bit host.
2. Creates `%ProgramData%\Jornada365\RestorePointManager` with a hardened ACL (owner Administrators; SYSTEM and Administrators full control; Users read and execute; no inheritance). A junction in its place is removed first.
3. Writes the engine and verifies its SHA-256.
4. Registers the Application event source `RestorePointManager`.
5. Registers the task `\Jornada365\RestorePointManager` (SYSTEM, boot + 5 min, every 15 min, one instance, 1 h limit).
6. Records `InstalledVersion`, `InstalledEngineSha256` and `InstalledAt` in the state key.
7. Starts the task once (first check).

Exit code 0 = installed, 1 = failure (details in the output and in `Logs\Install.log`). Running it again is safe: it replaces the engine and the task with the same version.
