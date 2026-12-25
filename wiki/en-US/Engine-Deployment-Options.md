**English** · [Português (Brasil)](Opcoes-de-Instalacao-do-Motor)

# Ways to install

The profile only writes settings. The program that reads them is installed once on each device, in one of these ways:

| | Win32 app | Remediation | Platform script | MSI with another tool |
| --- | --- | --- | --- | --- |
| Best for | **Almost everyone** | Tenants with the license, who also want a health report | Tenants that do not use Win32 apps | Group Policy, Configuration Manager, other MDM |
| Internet access from the device | Only Intune | github.com | github.com | As the tool does |
| Installs again if someone removes it | Yes, in about 24 hours | Yes, on its schedule | No | Depends on the tool |
| Report | Installed or not | Health, last result and last restore point of each device | Script ran or not | Depends on the tool |
| Windows license | Any | Enterprise E3/E5, Education A3/A5 or VDA | Any | Any |

All of them install the same MSI, so you can change from one to another at any time.

A good combination: install with the **Win32 app** and use the **Remediation only to report**, without the remediation script.

## Win32 app

[Part 3 of the step-by-step manual](Intune-Deployment-Step-by-Step#part-3-add-the-app).

## Remediations: report and repair

[Remediations](https://learn.microsoft.com/intune/device-management/tools/deploy-remediations) run a detection script on a schedule and, when it finds a problem, a second script that fixes it.

**Devices** > **Scripts and remediations** > **Create**:

| Setting | Value |
| --- | --- |
| Detection script file | `scripts\Detect-RestorePointManager.ps1` |
| Remediation script file | `scripts\Install-RestorePointManager.ps1`. Leave it empty if you only want the report. |
| Run this script using the logged-on credentials | **No** |
| Enforce script signature check | **No** |
| Run script in 64-bit PowerShell | **Yes** |
| Schedule | Daily |

The detection script writes one line for each device. To see it, open the remediation > **Device status** > **Columns** > **Pre-remediation detection output**:

| Output | Meaning |
| --- | --- |
| `Healthy \| 2.0.0 \| Result: Created \| Last check: … \| Last restore point: Intune - 2026-12-24 12:00 (…)` | Everything is fine |
| `Waiting \| 2.0.0 \| Result: WaitingForACPower \| …` | A restore point is due and waits for a condition |
| `Off \| 2.0.0 \| Result: NotEnabled \| …` | Installed, but the policy did not arrive |
| `Problem \| 2.0.0 \| Result: Failed \| …` | Someone should look at the device. The end of the line says why, for example that Windows refused the last restore point or that the scheduled task is missing. |
| `Not installed`, `Not up to date: version …` | The remediation script installs or updates it |

The first three are reported as *Without issues* and the others as *With issues*. **Export** gives you all devices in a CSV file.

If this banner appears, someone with the *Intune Administrator* role must confirm that your organization has one of the licenses, in **Tenant administration** > **Connectors and tokens** > **Windows data**:

![Remediations need a license](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/18-remediations-license-prereq.png)

## Platform script

`Install-RestorePointManager.ps1` downloads the MSI for the processor of the device from the GitHub release, checks its SHA-256 and installs it. Intune runs it once on each device.

**Devices** > **Scripts and remediations** > **Platform scripts** > **Add** > **Windows 10 and later**:

1. Name, for example *Restore Point Manager 2.0*:

![Name of the script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/19-script-basics.png)

2. Script `scripts\Install-RestorePointManager.ps1`, logged-on credentials **No**, signature check **No**, 64-bit PowerShell **Yes**:

![Settings of the script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/20-script-settings.png)

3. Assign it to the device group, review and create:

![Review of the script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/21-script-review.png)

The log is `%SystemRoot%\Logs\RestorePointManager\Setup.log`.

## MSI with another tool

| Task | Command |
| --- | --- |
| Install, update or repair | `msiexec /i RestorePointManager-x64.msi /qn` |
| Uninstall | `msiexec /x RestorePointManager-x64.msi /qn` |
| Install with a log | `msiexec /i RestorePointManager-x64.msi /qn /l*v C:\Windows\Temp\rpm.log` |

- It installs for the whole device, needs administrator rights and never restarts Windows.
- The same command installs, updates and repairs. A newer version replaces the older one, and an older one refuses to replace a newer one.
- It refuses Windows Server, versions of Windows before 1809, and devices with the other type of processor.
- Upgrade code, for detection: `{A5425F96-739D-4241-AF30-858C021389C3}`. It is the same in all versions.

## One device

Open the MSI, or run this in an elevated PowerShell, in the `scripts` folder of the package:

```powershell
powershell.exe -ExecutionPolicy Bypass -File .\Install-RestorePointManager.ps1
```

On a device without Internet access, give it the MSI:

```powershell
powershell.exe -ExecutionPolicy Bypass -File .\Install-RestorePointManager.ps1 -Msi ..\installers\RestorePointManager-x64.msi
```

## What the installer does

1. Copies the program to `C:\Program Files\Jornada365\RestorePointManager`, where only administrators can write.
2. Registers the source of its events in the Application log.
3. Creates the scheduled task `\Jornada365\Restore Point Manager`.
4. Removes version 1.0, if it is there, and keeps its restore points.
5. Starts the first check.

If a step fails, Windows Installer undoes all of them. In an upgrade, the version that was there keeps working.
