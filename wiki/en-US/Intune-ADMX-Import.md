**English** · [Português (Brasil)](Importacao-do-ADMX-no-Intune)

# Intune ADMX import

Intune *Imported Administrative templates* (custom ADMX ingestion) lets you upload your own ADMX/ADML pair and configure it like any built-in Administrative template.

## Which ADML to upload

Intune accepts **one ADML**, in the *ADML file for the default language* slot (en-US). The **content** of that ADML decides the language of the settings in the portal:

| You want the portal settings in | Upload |
| --- | --- |
| English | `policies/en-US/RestorePointManager.adml` |
| Portuguese (Brazil) | `policies/intune-pt-BR/RestorePointManager.adml` |

Both write exactly the same registry values. You can switch later: delete the import (only when no profile uses it) and import again with the other ADML.

## Steps

See [Intune deployment step by step, part 1](Intune-Deployment-Step-by-Step#part-1-import-the-admx).

![ADMX import](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/01-admx-import-files.png)

## Why this ADMX imports cleanly

Intune rejects many ADMX files. This one was built for its rules:

* **Self-contained**: no `<using>` references to `Windows.admx`, and its own `supportedOn` definition. Nothing else must be imported first.
* **Allowed registry path**: Intune blocks ADMX that write under `SOFTWARE\Policies\Microsoft\*` or `SOFTWARE\Microsoft\*`; this one writes only under `SOFTWARE\Policies\Jornada365\RestorePointManager`.
* Unique namespace `Jornada365.Policies.RestorePointManager` and prefix `j365rp`.
* Validated by a real import (status **Available**) and by the static tests in CI.

## Import errors

| Symptom | Cause | Fix |
| --- | --- | --- |
| *Upload failed* right after the import | A different file or an edited ADMX | Use the files from the release unchanged; the ADML must match the ADMX version |
| An error saying the namespace or file already exists | An older import of this ADMX | Update the existing import or delete it (only possible when no profile uses it) |
| Settings do not appear under **Imported Administrative templates** | The import is still *In progress* | Click **Refresh** until **Available** |
| Cannot delete the import | A profile uses it | Delete or edit the profile first |

## Updating to a new ADMX version

Releases keep the ADMX backward compatible whenever possible, so most updates only change the scripts. When a release does change the ADMX:

* If your portal shows a **Replace** action for the existing **RestorePointManager.admx**, use it: profiles keep the values of settings that still exist.
* Otherwise, Intune only deletes an import that no profile uses: note the profile values, delete the profile, delete the import, import the new files and create the profile again.

The [changelog](https://github.com/sesantanajr/Intune-RestorePointManager/blob/main/CHANGELOG.md) says when the ADMX changed.
