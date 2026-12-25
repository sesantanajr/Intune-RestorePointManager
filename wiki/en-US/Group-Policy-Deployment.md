**English** · [Português (Brasil)](Implantacao-por-GPO)

# Group Policy deployment

The same ADMX and the same MSI work with Active Directory.

## 1. Copy the policies to the Central Store

From the folder `policies` of the [zip](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) to `\\<domain>\SYSVOL\<domain>\Policies\PolicyDefinitions`:

| File | Folder |
| --- | --- |
| `RestorePointManager.admx` | `PolicyDefinitions` |
| `en-US\RestorePointManager.adml` | `PolicyDefinitions\en-US` |
| `pt-BR\RestorePointManager.adml` | `PolicyDefinitions\pt-BR`, for consoles in Portuguese |

Without a Central Store, use `C:\Windows\PolicyDefinitions` on the computer where you edit the policies. Do not copy the folder `extras`: it is only for Intune.

**Coming from version 1.0?** Replace the files. The GPOs keep their settings and show the new policies.

## 2. Create the GPO

1. In **Group Policy Management**, create a GPO and link it to the organizational unit of the computers.
2. Edit it: **Computer Configuration** > **Policies** > **Administrative Templates** > **Jornada 365** > **Restore Point Manager**.
3. Enable **Turn on scheduled restore points** and the other policies that you want. The [policy reference](Policy-Reference) explains each one, and there are [ready combinations](Reference-Profiles).

## 3. Install the MSI

With the tool that you already have, such as Configuration Manager:

```text
msiexec /i RestorePointManager-x64.msi /qn
```

Without a tool, use the same GPO:

1. Copy the MSI to a file share that *Domain Computers* can read.
2. **Computer Configuration** > **Policies** > **Software Settings** > **Software installation** > **New** > **Package**. Type the full network path, such as `\\server\share\RestorePointManager-x64.msi`, instead of browsing to a local folder, and choose **Assigned**.
3. The computers install it the next time they start. ARM devices need another GPO, with the ARM64 MSI.

The automated tests of the project install the MSI with `msiexec`. Try the software installation of Group Policy on one computer first.

## 4. Check a computer

```powershell
gpupdate /target:computer
& "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe" status
```

[Verifying a device](Verifying-a-Device) explains the result.

## Test without a domain

On a test computer, install the MSI and open the **Local Group Policy Editor** (`gpedit.msc`), after you copy the ADMX and the ADML to `C:\Windows\PolicyDefinitions`. Or write the values directly, in an elevated PowerShell:

```powershell
$key = 'HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager'
New-Item $key -Force | Out-Null
Set-ItemProperty $key Enabled 1 -Type DWord
Set-ItemProperty $key EnsureSystemProtection 1 -Type DWord
Set-ItemProperty $key MaxStoragePercent 10 -Type DWord
```

To finish the test, delete the key: `Remove-Item $key`.
