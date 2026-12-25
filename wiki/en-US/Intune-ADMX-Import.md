**English** · [Português (Brasil)](Importacao-do-ADMX-no-Intune)

# Intune ADMX import

The steps, with screenshots, are in [part 1 of the step-by-step manual](Intune-Deployment-Step-by-Step#part-1-import-the-policies). This page has the details.

## Which ADML to choose

The ADMX says which settings exist. The ADML has their texts, and so it decides the language of the settings in the Intune admin center:

| Language | ADML |
| --- | --- |
| English | `policies\en-US\RestorePointManager.adml` |
| Portuguese (Brazil) | `policies\pt-BR\RestorePointManager.adml` |

Intune keeps **one** ADML for each ADMX and always calls it *en-US*, whatever its language. The language does not change anything on the devices.

## Which ADMX to choose

| Tenant | Import |
| --- | --- |
| New | `policies\RestorePointManager.admx`: all policies |
| Already has the ADMX of version 1.0, with profiles | `policies\extras\RestorePointManagerExtras.admx`: only the [five new policies](Upgrade-and-Uninstall#the-new-policies) |

## Limits of Intune

The import is a [preview feature of Intune](https://learn.microsoft.com/intune/device-configuration/settings-catalog/import-custom-admx-templates):

- Up to 20 ADMX files in a tenant, of up to 1 MB each.
- An imported ADMX cannot be updated. It has to be deleted, together with the profiles that use it, and imported again.
- The settings are in **Templates** > **Imported Administrative templates**. They are not in the settings catalog.

These files need no other ADMX, and use only the types of settings that Intune accepts.

## Import errors

| What you see | Cause | Solution |
| --- | --- | --- |
| *Upload failed*, with a message about the namespace or about settings that already exist | This ADMX, or its version 1.0, was imported before | Keep the one that you have and add the [extra file](Upgrade-and-Uninstall#the-new-policies), or delete it and import again |
| *Upload failed*, for another reason | The ADMX and the ADML are from different versions, or were changed by hand | Take both from the same zip, without changes |
| The status stays *In progress* | Intune is still working | Wait some minutes and select **Refresh** |
| The settings do not appear in a new profile | The import is not *Available* yet, or you are in the settings catalog | Wait, and choose **Templates** > **Imported Administrative templates** |
| The ADMX cannot be deleted | A profile uses it | Delete the profile first |
| The import is not possible, or the button is disabled | Your role does not allow it | *Policy and Profile Manager* or *Intune Administrator* |
