**English** · [Português (Brasil)](Solucao-de-Problemas)

# Troubleshooting

Start here, in an elevated PowerShell on the device:

```powershell
& "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe" diagnose
```

It checks Windows, the policy, the scheduled task, the services, System Protection and the disk. For each problem it says how to fix it.

## No restore points

| What you see | Cause | Solution |
| --- | --- | --- |
| The program does not exist | The app was not installed | [The app is not installed](#the-app-is-not-installed) |
| `NotEnabled` | The profile did not arrive, or *Turn on scheduled restore points* is not enabled | Check the assignment, sync the device and wait 15 minutes |
| `Failed`, and the message mentions `SystemProtectionOff` | System Protection is off for the Windows drive | Enable [Turn on System Protection on the Windows drive](Policy-Reference#turn-on-system-protection-on-the-windows-drive) |
| `Failed`, with an error of `SRSetRestorePointW` | The disk is full, the restore point storage is too small, or a Volume Shadow Copy service has a problem | Free some space, raise *Maximum disk usage*, and look for errors of the sources `VSS` and `volsnap` in the event logs |
| `DisabledByWindowsPolicy` | Another profile or GPO enables *Turn off System Restore* | Set it to *Not configured*: **Administrative Templates** > **System** > **System Restore** |
| `WaitingForACPower` | The device is on battery | Plug it in, or change the [conditions](Policy-Reference#conditions-for-creating-restore-points) |
| `WaitingForDiskSpace` | The drive has less than the [minimum free space](Policy-Reference#minimum-free-space-on-the-windows-drive) | Free some space, or lower the minimum. A lower maximum number or disk usage of the restore points also frees space, at the next check |
| `SkippedRecentRestorePoint` | There is a restore point from the last minutes that you configured | Nothing: the device already has one |

After a failure the engine waits before it tries again: 15 minutes, then 30, up to 6 hours. To try at once, run `RestorePointManager.exe create`.

## The app is not installed

| What you see | Cause | Solution |
| --- | --- | --- |
| Intune shows no status for the app | The Intune Management Extension has not checked yet | Wait up to an hour, or restart its service on the device |
| *Not applicable* | Wrong architecture, or an old Windows | ARM devices need the ARM64 app. Windows must be 1809 or later. |
| Error `0x87D1041C` (installed, but not detected) | The detection rule does not match | Compare it with the [step-by-step manual](Intune-Deployment-Step-by-Step#part-3-add-the-app). The most common mistake is *Yes* in *Associated with a 32-bit app*. |
| Error 1603 (`0x80070643`) | A step of the installation failed | Look for `error` in the log of Windows Installer: run `msiexec /i RestorePointManager-x64.msi /qn /l*v C:\Windows\Temp\rpm.log` in an elevated prompt |
| Error 1625 (`0x80070659`) | A policy of the device forbids the installation | Check the policies of Windows Installer and App Control |
| Error 1633 (`0x80070661`), or 1603 on a device with an ARM processor | The MSI is for the other type of processor | Use the other one |
| Installed, but the program never runs | App Control, AppLocker or an attack surface reduction rule blocks it, because it is not signed | [The program is not signed](Security-Model#the-program-is-not-signed) |

The log of the Intune Management Extension is `C:\ProgramData\Microsoft\IntuneManagementExtension\Logs\IntuneManagementExtension.log`, and the one of the apps is `AppWorkload.log`, in the same folder.

## Something looks wrong

| What you see | Explanation |
| --- | --- |
| Two restore points on the first day | The first one is created right after the installation, and the second one at the scheduled time |
| A restore point every 15 minutes | The device still has version 1.0, which may not notice what it creates on recent versions of Windows. [Upgrade it](Upgrade-and-Uninstall#from-version-10). |
| Restore points at another time | The device was off or asleep, or it waited for a condition. The times are local to each device. |
| All devices create restore points at the same minute | [Spread the restore points over a period](Policy-Reference#spread-the-restore-points-over-a-period) |
| The name has another date format | The format in the policy is not valid. `status` shows a warning. |
| More restore points than the maximum | The limits only count the ones that Restore Point Manager created. They also wait for about 10 hours of use after a new installation finds older restore points, or after someone goes back to one. See [which restore points are its own](Architecture#which-restore-points-are-its-own). |
| Old restore points disappear | Windows deletes the oldest ones when the storage is full. A feature update of Windows usually deletes all of them. |
| Windows does not go back to an old restore point | Windows 11 version 24H2 and later only accept restore points that [pass security checks](https://learn.microsoft.com/windows/win32/sr/restoring-the-system), and may refuse the ones older than 60 days |
| A restore point on demand did not appear | The identifier was used before. Type a new one. |
| Event 1007 comes back every day | A version 1.0 script is still assigned and installs it again. [Remove the assignment](Upgrade-and-Uninstall#from-version-10). |
| The task runs for several minutes | It is waiting for the exact time of the next restore point |

## Before you open an issue

This puts everything useful in one file:

```powershell
$rpm = "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe"
$folder = New-Item "$env:TEMP\rpm-$(Get-Date -Format yyyyMMdd-HHmmss)" -ItemType Directory
[Console]::OutputEncoding = [Text.Encoding]::UTF8
foreach ($command in 'status', 'diagnose', 'list') { & $rpm $command | Out-File "$folder\$command.txt" -Encoding utf8 }
Copy-Item "$env:SystemRoot\Logs\RestorePointManager\*.log*" $folder
Get-ItemProperty HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager -ErrorAction Ignore | Out-File "$folder\policy.txt" -Encoding utf8
Compress-Archive "$folder\*" "$folder.zip"
"$folder.zip"
```

Look at the files before you share them. They can have the name of the device and the names of your restore points.

[Open an issue](https://github.com/sesantanajr/Intune-RestorePointManager/issues/new/choose)
