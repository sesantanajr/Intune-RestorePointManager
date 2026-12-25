**English** · [Português (Brasil)](Implantacao-no-Intune-Passo-a-Passo)

# Intune deployment step by step

From the download to a restore point on a pilot device: about 20 minutes in the portal, and then the devices need time to sync.

> The screenshots are from version 1.0 of the policies, in a real tenant, without its names. They show six settings; version 2.0 has eleven. The six kept their names and their places. The red numbers show where to click.

| Part | What |
| --- | --- |
| [1](#part-1-import-the-policies) | Import the policies (ADMX and ADML) |
| [2](#part-2-create-the-profile) | Create and assign the profile |
| [3](#part-3-add-the-app) | Add the app |
| [4](#part-4-check-the-pilot-device) | Check the pilot device |

## Before you start

- **Download** the [zip of the latest release](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) and extract it. The paths below are inside the folder `Intune-RestorePointManager-<version>`.
- **Role**: *Intune Administrator*, or *Policy and Profile Manager* together with *Application Manager*.
- **Pilot group**: a device group with a few Windows 10 or 11 devices, for example *RPM - Pilot*.
- **Version 1.0 in the tenant?** Follow [upgrade from version 1.0](Upgrade-and-Uninstall#from-version-10) instead. Most of the work is already done.

## Part 1. Import the policies

1. In the [Intune admin center](https://intune.microsoft.com), open **Devices** > **Configuration** > **Import ADMX** > **Import**.
2. **ADMX file** (1): `policies\RestorePointManager.admx`.
3. **ADML file for the default language** (2): `policies\en-US\RestorePointManager.adml`. For settings in Portuguese, use `policies\pt-BR\RestorePointManager.adml`. Intune accepts one of them.
4. **Next** (3).

![ADMX and ADML selected](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/01-admx-import-files.png)

5. Check the names (1) and select **Create** (2).

![Review of the import](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/02-admx-import-review.png)

6. Select **Refresh** until **RestorePointManager.admx** is **Available**. It usually takes less than a minute.

![The imported ADMX is available](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/03-admx-imported-available.png)

The upload failed? See [import errors](Intune-ADMX-Import#import-errors).

## Part 2. Create the profile

1. **Devices** > **Configuration** > **Policies** > **Create** > **New policy**.
2. **Platform** *Windows 10 and later* (1) and **Profile type** *Templates* (2). Search for `Imported`, choose **Imported Administrative templates** (3) and select **Create** (4).

![New profile with Imported Administrative templates](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/04-profile-create-imported-templates.png)

3. **Basics**: a name (1), for example *Restore Point Manager - Daily*, and a description (2). **Next** (3).

![Name and description of the profile](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/05-profile-basics.png)

4. **Configuration settings**: open **Computer Configuration** > **Jornada 365** > **Restore Point Manager** (1). The settings are on the right (2).

![The settings of Restore Point Manager](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/06-profile-settings-list.png)

5. Configure these settings. Each one starts with sensible values, so most of the time you choose **Enabled**, look at the values and select **OK**.

| Setting | Suggestion for a pilot |
| --- | --- |
| [Turn on scheduled restore points](Policy-Reference#turn-on-scheduled-restore-points) | **Enabled**. This is the only required one. |
| [Restore point name](Policy-Reference#restore-point-name) | Enabled, `Intune - {DATE} {TIME}` |
| [Restore point frequency](Policy-Reference#restore-point-frequency) | Enabled, *Daily* at `12:00` |
| [Turn on System Protection on the Windows drive](Policy-Reference#turn-on-system-protection-on-the-windows-drive) | **Enabled**, `10` %. Many devices come with System Protection off, and then Windows can refuse every restore point. |
| [Maximum number of restore points kept](Policy-Reference#maximum-number-of-restore-points-kept) | Enabled, `10` |
| [Conditions for creating restore points](Policy-Reference#conditions-for-creating-restore-points) | Enabled: not on battery, skip if there is one from the last `60` minutes |

The other five can wait: [spread over a period](Policy-Reference#spread-the-restore-points-over-a-period), [on demand](Policy-Reference#create-a-restore-point-now-on-demand), [minimum free space](Policy-Reference#minimum-free-space-on-the-windows-drive), [maximum age](Policy-Reference#maximum-age-of-the-restore-points-kept) and [detailed log](Policy-Reference#write-a-detailed-log).

<details>
<summary><b>Screenshots of each setting</b></summary>

**Turn on scheduled restore points**

![Turn on scheduled restore points](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/07-setting-enable.png)

**Restore point name**

![Restore point name](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/08-setting-name.png)

**Restore point frequency**: the options, and daily at 12:00

![Frequency options](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/09-setting-frequency-options.png)

![Daily at 12:00](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/10-setting-frequency-daily.png)

**Turn on System Protection on the Windows drive**

![System Protection with 10%](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/11-setting-system-protection.png)

**Maximum number of restore points kept**

![Keeping 10 restore points](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/12-setting-retention.png)

**Conditions for creating restore points**

![Conditions](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/13-setting-conditions.png)

</details>

6. The settings that you configured show **Enabled** (1). **Next** (2), and **Next** again on *Scope tags*.

![Settings enabled](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/14-profile-all-enabled.png)

7. **Assignments**: **Add groups** (1), choose the pilot device group, **Next** (2).

![Assignments](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/15-profile-assignments.png)

8. **Review + create**: check the settings (1) and select **Create** (2).

![Review of the profile](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/16-profile-review.png)

## Part 3. Add the app

The profile only writes settings on the device. The app has the engine that reads them.

1. Open **Apps** > **All apps** > **Create**. As the app type, choose **Windows app (Win32)** and select **Select**.
2. **App information** > **Select app package file**: `installers\RestorePointManager-x64.intunewin`. Name and publisher are filled in. A name such as *Restore Point Manager (x64)* helps when you also have ARM devices.
3. **Program**:

| Field | Value |
| --- | --- |
| Install command | `msiexec /i "RestorePointManager-x64.msi" /qn` |
| Uninstall command | The one that the portal filled in: `msiexec /x "{...}" /qn` |
| Allow available uninstall | No |
| Install behavior | **System** |
| Device restart behavior | **No specific action**. The app never needs a restart. |

4. **Requirements**: architecture **x64**, minimum operating system **Windows 10 1809**.
5. **Detection rules** > **Manually configure detection rules** > **Add**. If the portal added an MSI rule, delete it.

| Field | Value |
| --- | --- |
| Rule type | **File** |
| Path | `C:\Program Files\Jornada365\RestorePointManager` |
| File or folder | `RestorePointManager.exe` |
| Detection method | **String (version)** |
| Operator | **Greater than or equal to** |
| Value | `2.0.0` |
| Associated with a 32-bit app on 64-bit clients | **No** |

With this rule Intune installs the app again if someone deletes the program. An MSI rule would not notice, because the product would still be registered in Windows.

6. **Dependencies** and **Supersedence**: nothing.
7. **Assignments** > **Required** > **Add group**: the same pilot device group. To avoid notifications to the user, choose *Hide all toast notifications*.
8. **Review + create** > **Create**.

**Devices with ARM processors**: repeat this part with `RestorePointManager-arm64.intunewin`, `RestorePointManager-arm64.msi` and the architecture **ARM64**. Both apps can have the same group: each device only installs the app of its architecture.

No Win32 apps in your tenant? There are [other ways to install](Engine-Deployment-Options).

## Part 4. Check the pilot device

### How long it takes

| What | When |
| --- | --- |
| Profile | At the next sync of the device, usually in minutes. To hurry: **Sync** on the page of the device in Intune, or on the device in **Settings** > **Accounts** > **Access work or school**. |
| App | The Intune Management Extension looks for new apps every hour, and after a restart. To hurry on a pilot device: restart the service *Microsoft Intune Management Extension*. |
| First restore point | When both have arrived: right after the installation, or up to 15 minutes after the policy arrives. |

### In Intune

- Profile: **Devices** > **Configuration** > the profile. The device shows *Succeeded*.
- App: **Apps** > **All apps** > the app > **Device install status**. The device shows *Installed*.

### On the device

In an elevated PowerShell:

```powershell
& "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe" status
```

```text
Restore Point Manager 2.0.0

Health              Healthy
Policy              every day at 12:00
Last restore point  Intune - 2026-12-24 10:07 (2026-12-24 10:07:31)
Next restore point  2026-12-24 12:00:00
Last result         Created (2026-12-24 10:07:39)
                    Restore point "Intune - 2026-12-24 10:07" created (sequence 12).
Last check          2026-12-24 10:07:31
Created here        1 restore point still on this device
Windows             Windows 11 Enterprise 25H2 (26200.10251)
```

The first restore point is created at once and has the time of that moment. From then on, the schedule applies.

Something else? `diagnose` checks everything that a restore point needs and says what to fix:

```powershell
& "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe" diagnose
```

The meaning of each result is in [verifying a device](Verifying-a-Device#results).

### Roll out

1. Leave the pilot running for a few days.
2. Add a larger group, for example 10% of the devices, to the profile **and** to the app. Watch the disk usage.
3. Add the other groups. With many devices or virtual machines, [spread the restore points over a period](Policy-Reference#spread-the-restore-points-over-a-period).

To follow the health of all devices in one report, use [Remediations](Engine-Deployment-Options#remediations-report-and-repair).
