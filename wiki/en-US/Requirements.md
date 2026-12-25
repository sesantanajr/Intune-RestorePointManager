**English** · [Português (Brasil)](Requisitos)

# Requirements

## Devices

| Item | Requirement |
| --- | --- |
| Windows | Windows 10 version 1809 or later, or Windows 11, in the Pro, Enterprise or Education editions. Windows Server has no System Restore. |
| Processor | x64 or ARM64. There is no version for 32-bit Windows. |
| Services | *Volume Shadow Copy* (`VSS`) and *Microsoft Software Shadow Copy Provider* (`swprv`) must not be disabled. They start on their own when needed. |
| Disk | Free space on the Windows drive. Windows needs at least 300 MB for restore points; 5 to 10% of the drive is a good limit. |
| Windows policies | *Turn off System Restore* must not be enabled in another profile or GPO. |
| Application control | The program is not signed. If the devices use App Control for Business, AppLocker or attack surface reduction rules, read [the program is not signed](Security-Model#the-program-is-not-signed) first. |

The program does not need PowerShell or .NET, and it does not use the network.

## Tenant

| To | You need |
| --- | --- |
| Import the ADMX and create the profile | The role *Policy and Profile Manager* or *Intune Administrator* |
| Add the Win32 app | The role *Application Manager* or *Intune Administrator* |
| Use Remediations (optional) | Windows Enterprise E3 or E5, Education A3 or A5, or Windows VDA per user, and the Windows license verification turned on in **Tenant administration** > **Connectors and tokens** > **Windows data** |
| Assign | A device group. The policies are for computers, not for users. |

Win32 apps are installed by the Intune Management Extension, which Intune puts on the device by itself. The devices must be Microsoft Entra joined, registered or hybrid joined.

## Files

Everything is in [one zip](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip):

| File | Used in |
| --- | --- |
| `installers\RestorePointManager-x64.intunewin`, `-arm64.intunewin` | [Intune Win32 app](Intune-Deployment-Step-by-Step#part-3-add-the-app) |
| `installers\RestorePointManager-x64.msi`, `-arm64.msi` | [Other tools](Engine-Deployment-Options), or a single device |
| `policies\RestorePointManager.admx` | Intune import, or the Central Store of Group Policy |
| `policies\en-US\RestorePointManager.adml` | The same, for a console in English |
| `policies\pt-BR\RestorePointManager.adml` | The same, for a console in Portuguese |
| `policies\extras\` | Only for tenants that [already have the 1.0 ADMX](Upgrade-and-Uninstall#the-new-policies) |
| `scripts\Install-RestorePointManager.ps1` | Platform script or Remediation, instead of the Win32 app |
| `scripts\Detect-RestorePointManager.ps1` | [Remediation](Engine-Deployment-Options#remediations-report-and-repair): report and repair |
| `scripts\Uninstall-RestorePointManager.ps1` | Removal by script |
