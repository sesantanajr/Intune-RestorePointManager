**English** · [Português (Brasil)](Atualizacao-e-Desinstalacao)

# Upgrade and uninstall

## From version 1.0

Version 2.0 replaces the scripts of version 1.0 with an app. Your profiles stay as they are: the names and the values of the policies are the same.

1. **Remove the assignment of the 1.0 script** (*platform script* or *Remediation*) in Intune. If it stays, it installs version 1.0 again, and version 2.0 removes it again every time (event 1007).
2. **Add the app**, as in [part 3 of the step-by-step manual](Intune-Deployment-Step-by-Step#part-3-add-the-app), first for a pilot group.

On each device the installer removes the task, the files and the values of version 1.0. The restore points that version 1.0 created stay on the device. Version 2.0 recognizes them [by their names](Architecture#which-restore-points-are-its-own), so change the *Restore point name* policy only some days after the upgrade. The maximum number and age apply to them after about 10 hours of use, and so does a lower disk limit.

Version 1.0 can leave the [24-hour limit](Architecture#the-24-hour-limit) of Windows turned off. The first run of version 2.0 turns it on again, also on devices without the policy. If you turned it off on purpose, with `SystemRestorePointCreationFrequency` = 0, do it again after the upgrade.

Do not run the uninstall script of version 1.0 after the upgrade. It deletes registry values and the event source, which version 2.0 also uses. If it happened, install the app again to repair it.

Two reasons not to wait:

- Version 1.0 has a [security problem](Security-Model#version-10).
- On recent versions of Windows, version 1.0 may not notice that it has created a restore point. Then it reports a failure and creates another one every 15 minutes.

The [changelog](https://github.com/sesantanajr/Intune-RestorePointManager/blob/main/CHANGELOG.md) has everything else.

### The new policies

Version 2.0 has five more policies. Intune does not update an ADMX that is already imported, so there are two ways to get them:

| | Add the extra file | Import again |
| --- | --- | --- |
| Best for | **Tenants with profiles in use** | Tenants with one or two profiles |
| What to do | Import `policies\extras\RestorePointManagerExtras.admx` and its ADML, next to what you already have. The new policies are in the category *Restore Point Manager (2.0)*. Create a second profile for them. | Take note of the settings, delete the profiles, delete the imported ADMX, import the new one and create the profiles again |
| Effect on devices | None | While there is no profile, devices do not create restore points |
| Result | Two profiles | One profile with all policies |

Use only one of them: do not import the extra file together with the complete ADMX of version 2.0.

You do not need the new policies to upgrade. Everything works as in 1.0 without them.

With **Group Policy** there is nothing to choose: [replace the files in the Central Store](Group-Policy-Deployment) with the new ones.

## To a newer version

Look at the [release notes](https://github.com/sesantanajr/Intune-RestorePointManager/releases) first. Then, according to how you installed:

**Win32 app, new app that supersedes the old one** (recommended, because you can go in stages)

1. Add the new version as a [new app](Intune-Deployment-Step-by-Step#part-3-add-the-app), with its version in the detection rule.
2. In **Supersedence**, add the previous app and leave *Uninstall previous version* as **No**: the installer updates by itself.
3. Assign the new app to a pilot group and then to the others.

**Win32 app, same app**

1. In the properties of the app, replace the package file.
2. Change the version of the detection rule. Without this, Intune considers the devices up to date.

**Remediation or platform script**: replace the scripts with the ones of the new version.

**MSI**: install the new one over the old one.

The state, the restore points and the log are kept. If the update fails, Windows Installer puts the previous version back.

## Uninstall

1. Remove the assignment of the profile. Intune removes the settings from the devices, and the engine stops creating restore points.
2. In the app, move the group from **Required** to **Uninstall**.

If you installed in another way, remove its assignment and run `scripts\Uninstall-RestorePointManager.ps1` as a platform script, with the same options.

| Removed | Kept |
| --- | --- |
| The program, the scheduled task and the event source | The restore points: they belong to Windows |
| The log and the saved state | System Protection and its disk limit, as they are |
| | The policy values, which belong to Intune or Group Policy |

If you install the app again, the engine finds its restore points [by their names](Architecture#which-restore-points-are-its-own), and they count for the maximum number and age again.

To also delete the restore points of a device: **System Protection** > **Configure** > **Delete**. This deletes **all** restore points, including the ones of Windows.
