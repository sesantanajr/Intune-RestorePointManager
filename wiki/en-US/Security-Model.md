**English** · [Português (Brasil)](Modelo-de-Seguranca)

# Security model

The engine runs as SYSTEM, because Windows only lets administrators create restore points. So the rule is: **nothing that a standard user can change has any effect on it**.

| What | Who can change it | How |
| --- | --- | --- |
| Program, in `C:\Program Files` | Administrators and SYSTEM | Permissions of Program Files |
| Policy, in `HKLM\SOFTWARE\Policies` | Administrators, Intune and Group Policy | Permissions of the key |
| State, in `HKLM\SOFTWARE\Jornada365` | Administrators and SYSTEM | Permissions of `HKLM\SOFTWARE` |
| Log and lock file, in `%SystemRoot%\Logs` | Administrators and SYSTEM. Users can read the log. | Permissions of the Windows folder |
| Scheduled task | Administrators and SYSTEM. Users can see it. | Permissions of the task |

- **No network.** The program has no network code. Only the script `Install-RestorePointManager.ps1` downloads something: the MSI of its version, whose hash it checks.
- **No other programs.** It starts no PowerShell and no command line. It uses the interfaces of Windows directly, and loads libraries only from the Windows folder.
- **Checked input.** Every value of the policy has a type, a range and a maximum length. What does not fit is replaced with the default. Control characters are removed from names.
- **Careful deletion.** It only deletes [restore points that it created](Architecture#which-restore-points-are-its-own).
- **Few dependencies.** Besides the standard library of Rust, only the [Windows libraries of Microsoft](https://github.com/microsoft/windows-rs), in fixed versions.

## Check that a file is genuine

GitHub Actions builds the files of each release from the public source code. There are two ways to check that a file is one of them.

**Hash.** Compare the result with `SHA256SUMS.txt`, in the [release](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest):

```powershell
Get-FileHash .\RestorePointManager-x64.msi
```

**Attestation.** This is stronger, because it does not depend on the release page. It proves which source code and which workflow made the file. It needs the [GitHub CLI](https://cli.github.com):

```powershell
gh attestation verify .\RestorePointManager-x64.msi --repo sesantanajr/Intune-RestorePointManager
```

## The program is not signed

The program and the installers have no code-signing certificate. Intune installs them all the same, but some protections treat unsigned programs in another way:

| If your devices have | What happens | What to do |
| --- | --- | --- |
| **App Control for Business** | Blocks the program, unless a rule allows it | Make the Intune Management Extension a [managed installer](https://learn.microsoft.com/intune/device-configuration/endpoint-security/manage-app-control) and turn on *Trust apps from managed installers* before you deploy the app |
| **AppLocker** | The default rules allow Program Files | Without the default rules, allow the program by its hash or folder |
| **Attack surface reduction rule** *Block executable files from running unless they meet a prevalence, age, or trusted list criterion* | Can block a new program that few devices have | Add `%ProgramFiles%\Jornada365\RestorePointManager\RestorePointManager.exe` to the [exclusions of this rule](https://learn.microsoft.com/defender-endpoint/attack-surface-reduction-rules-configure) |
| **SmartScreen** | Warns a person who downloads the MSI with a browser and opens it | Does not affect Intune |

Organizations that have their own certificate can [sign the program](Building-from-Source#sign-with-your-own-certificate).

## Version 1.0

**Update all devices that have version 1.0.** It protected its folder `%ProgramData%\Jornada365\RestorePointManager`, but not the folder `Jornada365` above it. Any user can create folders in `%ProgramData%`. Whoever created `Jornada365` before the installation was its owner, and could later rename the protected folder and put another one in its place, with another engine. That engine would run as SYSTEM.

Version 2.0 lives in Program Files, where this is not possible. When it is installed, it removes the task and the folder of version 1.0, without following links that someone may have left there.

## Limits

- An administrator of the device can stop the task, delete the restore points or remove the program. The app and the [Remediation](Engine-Deployment-Options#remediations-report-and-repair) install it again.
- Restore points do not protect against ransomware or against anyone with administrator rights, who can delete them.
- Going back to a restore point can also undo security updates. Let Windows Update run afterwards.

## Report a security problem

See [SECURITY.md](https://github.com/sesantanajr/Intune-RestorePointManager/blob/main/SECURITY.md).
