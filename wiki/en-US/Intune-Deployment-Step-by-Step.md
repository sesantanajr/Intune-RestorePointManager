**English** · [Português (Brasil)](Implantacao-no-Intune-Passo-a-Passo)

# Intune deployment step by step

This manual takes you from the downloaded files to the first restore point on a pilot device. It takes about 15 minutes in the portal. The screenshots come from a real tenant; tenant names, accounts and unrelated objects were removed. Numbered red marks show where to click, in order.

| Part | What | Time |
| --- | --- | --- |
| [1](#part-1-import-the-admx) | Import the ADMX and ADML | 3 min |
| [2](#part-2-create-the-configuration-profile) | Create the configuration profile | 7 min |
| [3](#part-3-install-the-engine-with-a-platform-script) | Install the engine | 3 min |
| [4](#part-4-check-the-pilot-device) | Check the pilot device | after the next sync |

Before you start: create a **device group** for the pilot (for example *RPM - Pilot*) with one or two Windows 10/11 devices, and download the files listed in [Requirements](Requirements#files-you-need).

## Part 1. Import the ADMX

1. Open the [Intune admin center](https://intune.microsoft.com) > **Devices** > **Configuration** > **Import ADMX** tab > **Import**.
2. **ADMX file**: `policies/RestorePointManager.admx` (1).
3. **ADML file for the default language**: `policies/en-US/RestorePointManager.adml` for an English UI, or `policies/intune-pt-BR/RestorePointManager.adml` for a Portuguese UI (2). Intune accepts one ADML, in this slot; its content may be in another language.
4. **Next** (3).

![ADMX and ADML selected](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/01-admx-import-files.png)

5. Check the summary and click **Create**.

![Review + create of the ADMX import](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/02-admx-import-review.png)

6. Click **Refresh** until **RestorePointManager.admx** shows the status **Available** (usually less than a minute).

![Imported ADMX with status Available](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/03-admx-imported-available.png)

> If the status is *Upload failed*, see [Intune ADMX import](Intune-ADMX-Import#import-errors).

## Part 2. Create the configuration profile

1. **Devices** > **Configuration** > **Policies** tab > **Create** > **New policy**.
2. **Platform**: *Windows 10 and later* (1). **Profile type**: *Templates* (2). Pick **Imported Administrative templates** (3) and click **Create** (4).

![Create a profile with Imported Administrative templates](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/04-profile-create-imported-templates.png)

3. **Basics**: give it a name (1), for example *RPM - Daily restore point*, and a description (2) that says what it does. **Next** (3).

![Profile name and description](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/05-profile-basics.png)

4. **Configuration settings**: open **Computer Configuration** > **Jornada 365** > **Restore Point Manager** (1). The six settings appear on the right (2).

![The six Restore Point Manager settings](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/06-profile-settings-list.png)

### 2.1 Turn on scheduled restore points (required)

Click the setting, select **Enabled** (1) and **OK** (2). This is the master switch: without it nothing happens.

![Turn on scheduled restore points](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/07-setting-enable.png)

### 2.2 Restore point name

Select **Enabled** (1) and set the name (2):

| Field | Example | Result |
| --- | --- | --- |
| Name template | `Intune - {DATE} {TIME}` | |
| Date format | `yyyy-MM-dd` | |
| Time format | `HH:mm` | `Intune - 2026-12-12 12:00` |
| Type | System settings change (recommended) | |

Click **OK** (3). All placeholders and format codes are in [Restore point name](Restore-Point-Name).

![Restore point name](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/08-setting-name.png)

### 2.3 Restore point frequency

Select **Enabled** (1) and choose the **Frequency** (2):

![Frequency options](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/09-setting-frequency-options.png)

For a daily restore point at noon: **Daily** (1), **Time of day** `12:00` (2). Leave *Also create at every startup* (3) unchecked unless you also want one after each restart. **OK** (4).

![Daily at 12:00](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/10-setting-frequency-daily.png)

Fields that do not apply to the chosen frequency are ignored (for example, *Day of the week* when the frequency is daily). See [Frequency and schedule](Frequency-and-Schedule).

### 2.4 Turn on System Protection on the Windows drive

Recommended: many new devices ship with System Protection off, and then Windows refuses every restore point. Select **Enabled** (1), set **Maximum disk usage** to `10` % (2) and **OK** (3).

![System Protection with 10 %](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/11-setting-system-protection.png)

### 2.5 Maximum number of restore points kept

Select **Enabled** (1), set `10` (2) and **OK** (3). Only restore points created by this solution count and are removed; Windows Update and installer restore points are never touched.

![Retention of 10 restore points](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/12-setting-retention.png)

### 2.6 Conditions for creating restore points

Select **Enabled** (1), check **Do not create on battery power** (2) and set **Skip if a restore point was created in the last N minutes** to `60` (3). **OK** (4).

![Conditions](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/13-setting-conditions.png)

### 2.7 Review and assign

5. All six settings now show **Enabled** (1). **Next** (2), then **Next** on *Scope tags*.

![All six settings enabled](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/14-profile-all-enabled.png)

6. **Assignments**: **Add groups** (1) and pick the pilot device group. **Next** (2).

![Assignments](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/15-profile-assignments.png)

> Assign to **device groups**. The settings are computer settings; a user group also works but only applies after a user from that group signs in.

7. **Review + create**: check the settings (1) and click **Create** (2).

![Review + create of the profile](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/16-profile-review.png)

8. The profile appears in the list.

![Profile created](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/17-profile-created.png)

## Part 3. Install the engine with a platform script

The profile only writes settings to the registry. The engine reads them. Install it with a platform script (any license) or with Remediations (see [Engine deployment options](Engine-Deployment-Options)).

1. **Devices** > **Scripts and remediations** > **Platform scripts** tab > **Add** > **Windows 10 and later**.
2. **Basics**: name (1), for example *RPM - Engine install*, and description (2). **Next** (3).

![Script name and description](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/19-script-basics.png)

3. **Script settings**:

| Setting | Value | Why |
| --- | --- | --- |
| Script location (1) | `scripts/Install-RestorePointManager.ps1` | The installer, with the engine inside |
| Run this script using the logged on credentials (2) | **No** | Must run as SYSTEM |
| Enforce script signature check (3) | **No** | The script is not signed (sign it if your devices require it) |
| Run script in 64 bit PowerShell Host (4) | **Yes** | The task and registry must be written in the 64-bit view (the script also relaunches itself in 64-bit) |

**Next** (5).

![Script settings](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/20-script-settings.png)

4. **Assignments**: the same device group as the profile. **Next**.
5. **Review + create**: check the settings (1) and click **Create** (2).

![Review + add of the script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/21-script-review.png)

6. The script appears in the list.

![Script created](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/22-script-created.png)

## Part 4. Check the pilot device

The profile and the script arrive at the next Intune sync (you can force it in **Settings** > **Accounts** > **Access work or school** > *Info* > **Sync**, or with **Sync** on the device page in Intune). The platform script runs once; the scheduled task runs a first check right after the install.

On the device, in an elevated PowerShell:

```powershell
Get-ItemProperty HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager     # the policy
Get-ScheduledTask -TaskPath \Jornada365\ -TaskName RestorePointManager        # the engine
Get-ItemProperty HKLM:\SOFTWARE\Jornada365\RestorePointManager\State         # last result
Get-ComputerRestorePoint | Select-Object SequenceNumber, Description, CreationTime
```

The first check after install creates a restore point (`LastResult = Created`, reason `FirstRun`). Next ones follow the frequency. Full checklist in [Verifying a device](Verifying-a-Device). When the pilot is good, add the production groups to both the profile and the script.
