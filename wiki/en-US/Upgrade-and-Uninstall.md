**English** · [Português (Brasil)](Atualizacao-e-Desinstalacao)

# Upgrade and uninstall

## Upgrade

1. Download the new release.
2. **Platform script**: open the existing script in Intune > **Properties** > **Script settings** > upload the new `Install-RestorePointManager.ps1`. Intune runs a script again when its content changes.
   **Remediations**: replace both the detection and the remediation scripts. Detection reports `Outdated` on devices with the old engine and the remediation updates them.
3. If the release notes say the ADMX changed, update the import too ([Intune ADMX import](Intune-ADMX-Import#updating-to-a-new-admx-version)).

State, owned restore points and the log are kept across upgrades.

## Uninstall

1. Remove the **assignment** of the profile (or delete it). Intune removes the policy values from the devices.
2. Remove the assignment of the install platform script or remediation.
3. Deploy `scripts/Uninstall-RestorePointManager.ps1` as a platform script (SYSTEM, 64-bit) to the same devices.

The uninstaller removes the scheduled task, the `%ProgramData%\Jornada365\RestorePointManager` folder, the `HKLM\SOFTWARE\Jornada365\RestorePointManager` key and the event source. It **keeps**:

* restore points already created: they belong to Windows System Restore. Delete them in *System Properties* > *System Protection* > *Configure* > *Delete* if you want;
* System Protection and its disk limit, as they are;
* the policy key, which belongs to Intune or Group Policy.

Exit code 0 = removed (or not present), 1 = failure.
