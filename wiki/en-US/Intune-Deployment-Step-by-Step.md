**English** · [Português (Brasil)](Implantacao-no-Intune-Passo-a-Passo)

# Intune deployment step by step

From the downloaded zip to a verified restore point on a pilot device: about 15 minutes in the portal, then one sync. Numbered red marks in the screenshots show where to click, in order. The screenshots come from a real tenant; tenant names, accounts and unrelated objects were removed, and nothing was assigned there (that is why they show *No groups selected* and *Assigned: No*).

## Before you start

- [ ] **Download** the [zip of the latest release](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) and extract it. It creates `Intune-RestorePointManager-<version>\`; the paths below are relative to that folder.
- [ ] **Role**: Intune Administrator, or Policy and Profile Manager.
- [ ] **Pilot group**: a device group (for example *RPM - Pilot*) with one or two Windows 10 1809+ or Windows 11 devices (Pro, Enterprise or Education).
- [ ] **Order**: do the parts in order. The order is not critical (without the policy the engine waits; without the engine the policy only sits in the registry), but this order gives the first restore point fastest.

| Part | What | Time |
| --- | --- | --- |
| [1](#part-1-import-the-admx) | Import the ADMX and ADML | 3 min |
| [2](#part-2-create-and-assign-the-profile) | Create and assign the profile | 7 min |
| [3](#part-3-install-the-engine) | Install the engine (platform script) | 3 min |
| [4](#part-4-verify-the-pilot-device) | Verify the pilot device | after the device syncs (minutes to a few hours) |

## Part 1. Import the ADMX

1. [Intune admin center](https://intune.microsoft.com) > **Devices** > **Configuration** > **Import ADMX** tab > **Import**.
2. **ADMX file**: `policies\RestorePointManager.admx` (1).
3. **ADML file for the default language** (2): `policies\en-US\RestorePointManager.adml` for English settings, or `policies\intune-pt-BR\RestorePointManager.adml` for Portuguese settings. Intune accepts only one ADML, always in this slot.
4. **Next** (3).

![ADMX and ADML selected](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/01-admx-import-files.png)

5. Check the summary (1) and click **Create** (2).

![Review + create of the ADMX import](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/02-admx-import-review.png)

6. Click **Refresh** until **RestorePointManager.admx** shows **Available**, usually within a minute.

![Imported ADMX with status Available](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/03-admx-imported-available.png)

> **Upload failed?** See [import errors](Intune-ADMX-Import#import-errors).

## Part 2. Create and assign the profile

1. **Devices** > **Configuration** > **Policies** tab > **Create** > **New policy**.
2. **Platform** *Windows 10 and later* (1), **Profile type** *Templates* (2). Type `Imported` in the search box, pick **Imported Administrative templates** (3) and click **Create** (4).

![Create a profile with Imported Administrative templates](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/04-profile-create-imported-templates.png)

3. **Basics**: a name (1), for example *Restore Point Manager - Daily*, and a description (2). **Next** (3).

![Profile name and description](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/05-profile-basics.png)

4. **Configuration settings**: open **Computer Configuration** > **Jornada 365** > **Restore Point Manager** (1). The six settings appear on the right, in alphabetical order (2).

![The six Restore Point Manager settings](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/06-profile-settings-list.png)

5. Configure the six settings as below. **The fields are pre-filled with the recommended values**: for each setting you usually only select **Enabled**, check and click **OK**.

### 2a. Turn on scheduled restore points (required)

**Enabled** (1) > **OK** (2). This is the master switch: without it nothing is created.

![Turn on scheduled restore points](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/07-setting-enable.png)

### 2b. Restore point name

**Enabled** (1). Keep or change the fields (2), then **OK** (3).

| Field | Pre-filled value | Gives |
| --- | --- | --- |
| Name template | `Intune - {DATE} {TIME}` | `Intune - 2026-12-12 12:00` |
| Date format | `yyyy-MM-dd` | |
| Time format | `HH:mm` | |
| Type | System settings change (recommended) | |

Other placeholders and formats: [Restore point name](Restore-Point-Name).

![Restore point name](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/08-setting-name.png)

### 2c. Restore point frequency

**Enabled** (1) and pick the **Frequency** (2): every N hours, daily, weekly, monthly or at every startup.

![Frequency options](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/09-setting-frequency-options.png)

For one restore point a day at noon: **Daily** (1), **Time of day** `12:00` (2), *Also create at every startup* unchecked (3), **OK** (4). Fields that do not apply to the chosen frequency are ignored.

![Daily at 12:00](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/10-setting-frequency-daily.png)

### 2d. Turn on System Protection on the Windows drive (recommended)

Many devices ship with System Protection off, and then Windows refuses every restore point. **Enabled** (1), **Maximum disk usage** `10` (2), **OK** (3).

![System Protection with 10 %](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/11-setting-system-protection.png)

### 2e. Maximum number of restore points kept

**Enabled** (1), `10` (2), **OK** (3). Only restore points created by this solution count and are deleted; Windows Update and installer restore points are never touched.

![Retention of 10 restore points](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/12-setting-retention.png)

### 2f. Conditions for creating restore points

**Enabled** (1). Leave **Do not create on battery power** ticked (2); it is ticked by default. Change **Skip if a restore point was created in the last N minutes** from `0` to `60` (3). **OK** (4).

![Conditions](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/13-setting-conditions.png)

### 2g. Assign and create

1. The six settings show **Enabled** (1). **Next** (2), then **Next** on *Scope tags*.

![All six settings enabled](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/14-profile-all-enabled.png)

2. **Assignments**: under *Included groups* click **Add groups** (1), select the pilot device group, then **Next** (2). Use a **device** group: these are computer settings.

![Assignments](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/15-profile-assignments.png)

3. **Review + create**: check the settings (1; scroll to see all six) and click **Create** (2).

![Review + create of the profile](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/16-profile-review.png)

4. The profile appears in the list.

![Profile created](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/17-profile-created.png)

## Part 3. Install the engine

The profile only writes settings; the engine reads them. This part uses a platform script, which works with any Intune license. For self-repair and reporting with Remediations, see [Engine deployment options](Engine-Deployment-Options).

1. **Devices** > **Scripts and remediations** > **Platform scripts** tab > **Add** > **Windows 10 and later**.
2. **Basics**: a name (1), for example *Restore Point Manager - Engine*, and a description (2). **Next** (3).

![Script name and description](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/19-script-basics.png)

3. **Script settings**, then **Next** (5):

| # | Setting | Value |
| --- | --- | --- |
| 1 | Script location | `scripts\Install-RestorePointManager.ps1` |
| 2 | Run this script using the logged on credentials | **No** (runs as SYSTEM) |
| 3 | Enforce script signature check | **No** (the script is not signed) |
| 4 | Run script in 64 bit PowerShell Host | **Yes** |

![Script settings](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/20-script-settings.png)

4. **Assignments**: **Add groups** > the same pilot device group > **Next**.
5. **Review + add**: check the settings (1) and click **Create** (2).

![Review of the script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/21-script-review.png)

6. The script appears in the list.

![Script created](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/22-script-created.png)

## Part 4. Verify the pilot device

### How long to wait

| What | When |
| --- | --- |
| Profile (policy in the registry) | At the next device check-in, usually minutes. Speed it up with **Sync** on the device page in Intune, or on the device: **Settings** > **Accounts** > **Access work or school** > the account > **Info** > **Sync**. |
| Platform script (engine) | At the next check-in of the Intune Management Extension: after a restart of the device, or on its periodic cycle (it can take a few hours). To speed it up on a pilot, restart the *Microsoft Intune Management Extension* service. |
| First restore point | At the engine's first check after both have arrived: right after the install, or at most 15 minutes after the policy arrives. |

### Check in Intune

* Profile: **Devices** > **Configuration** > the profile > **Device status** (or the device > **Device configuration**): *Succeeded*.
* Script: **Devices** > **Scripts and remediations** > **Platform scripts** > the script > **Device status**: *Success*.

### Check on the device (elevated PowerShell)

```powershell
Get-ItemProperty HKLM:\SOFTWARE\Jornada365\RestorePointManager\State | Format-List LastRun, LastResult, LastMessage
Get-ComputerRestorePoint | Format-Table SequenceNumber, CreationTime, Description
```

Success looks like this (the first restore point carries the time of the first check, not 12:00):

```text
LastRun     : 2026-12-12T10:07:31.4521877-03:00
LastResult  : Created
LastMessage : Restore point "Intune - 2026-12-12 10:07" created (sequence 12).

SequenceNumber CreationTime        Description
-------------- ------------        -----------
            12 12/12/2026 10:07:35 Intune - 2026-12-12 10:07
```

Then the schedule takes over: on a daily 12:00 profile the next one is `Intune - 2026-12-12 12:00`.

**Another result?** `NotEnabled` means the policy has not arrived yet (sync and wait 15 minutes). `WaitingForACPower` means the laptop is on battery. `SkippedRecentRestorePoint` means another restore point was newer than 60 minutes. Everything else: [LastResult values](Verifying-a-Device#lastresult-values) and [Troubleshooting](Troubleshooting).

**Want proof right now?** This creates a restore point immediately, ignoring the schedule and conditions (the policy must be enabled):

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$env:ProgramData\Jornada365\RestorePointManager\RestorePointManager.ps1" -Force
```

### Roll out

When the pilot is good, add the production groups to **both** the profile and the script. Suggested rings and other configurations: [Reference profiles](Reference-Profiles).
