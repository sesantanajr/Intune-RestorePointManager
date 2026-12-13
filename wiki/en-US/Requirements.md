**English** · [Português (Brasil)](Requisitos)

# Requirements

## Devices

| Item | Requirement |
| --- | --- |
| Operating system | Windows 10 version 1809 or later or Windows 11, client editions (Pro, Enterprise, Education). System Restore does not exist on Windows Server. |
| PowerShell | Windows PowerShell 5.1 (built into Windows). PowerShell 7 is not needed. |
| Services | Volume Shadow Copy (`VSS`) and Microsoft Software Shadow Copy Provider must not be disabled. |
| Disk | Free space on the Windows drive for shadow storage; the [System Protection](Policy-Reference#4-turn-on-system-protection-on-the-windows-drive) setting can reserve it. |
| Policies | System Restore must not be turned off by the Windows policy *Turn off System Restore* (`DisableSR`). |
| Execution policy | A Group Policy `AllSigned` execution policy blocks unsigned scripts; sign the scripts in that case. |

## Tenant

| Item | Requirement |
| --- | --- |
| Intune role | Policy and Profile Manager (or Intune Administrator) to import the ADMX and create the profile and the script. |
| License for the platform script | Any Intune license. |
| License for Remediations (optional) | Windows Enterprise E3/E5, Education A3/A5 or Windows 365/AVD equivalents, **and** *Windows license verification* turned on under **Tenant administration** > **Connectors and tokens** > **Windows data**. |
| Devices | Enrolled, Entra joined or hybrid joined, in a device group. |

![Remediations require Windows license verification](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/18-remediations-license-prereq.png)

*When the license verification is off, Intune shows this banner on the Remediations page. Use the [platform script](Engine-Deployment-Options) in that case.*

## Files you need

All of them are in one zip: **[download the latest release](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip)**. Or take them from the `main` branch:

| File | Used in |
| --- | --- |
| `policies/RestorePointManager.admx` | Intune ADMX import / Group Policy Central Store |
| `policies/en-US/RestorePointManager.adml` | Intune ADMX import (English UI) |
| `policies/intune-pt-BR/RestorePointManager.adml` | Intune ADMX import (Portuguese UI) |
| `scripts/Install-RestorePointManager.ps1` | Platform script, or remediation script |
| `scripts/Detect-RestorePointManager.ps1` | Remediations detection script |
| `scripts/Uninstall-RestorePointManager.ps1` | Removal |
