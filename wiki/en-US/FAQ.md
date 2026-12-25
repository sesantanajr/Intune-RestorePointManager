**English** · [Português (Brasil)](Perguntas-Frequentes)

# FAQ

## Before you deploy

**Is a restore point a backup?**
No. It has system files, drivers, programs and the registry, and it is on the same disk. It does not have the documents of the user. Use OneDrive or a backup for them.

**Does Windows not create restore points by itself?**
Sometimes, before some updates and installations, if System Protection is on. On many new devices it is off. There is no Windows policy to create them on a schedule.

**Is it the same as *Point-in-time restore* of Windows 11?**
No. [Point-in-time restore](https://learn.microsoft.com/windows/configuration/point-in-time-restore) is a newer feature of Windows 11. It takes the whole device, user files included, back to a moment of the last 72 hours at most. System Restore exists in all supported versions of Windows, can keep restore points for weeks and does not change the documents of the user. Both use the same disk space: before you use them together, read the [limits](Known-Limitations#limits-of-system-restore).

**How much disk space does it use?**
At most what you set in *Maximum disk usage*. Restore points only store changes, so the use depends on how much changes on the device. When the space is full, Windows deletes the oldest ones.

**Does it slow down the device?**
A check takes some milliseconds. The creation of a restore point takes from some seconds to a minute, with some disk activity. The task runs with low priority.

**Does it need the Internet?**
No, only to install it.

**Does it work without Intune?**
Yes, with [Group Policy](Group-Policy-Deployment) or with any tool that installs an MSI and writes registry values.

**Does it work on Windows Home?**
Windows Home has System Restore, but it cannot be managed by Intune or Group Policy. The project does not test it.

**Does it work on Windows Server?**
No. Windows Server has no System Restore, and the installer says so.

**Why is the program not signed?**
A code-signing certificate has a yearly cost, and this is a free project. See [what this means for your devices](Security-Model#the-program-is-not-signed).

## Restore points

**How does a user go back to a restore point?**
With administrator rights: search for *Create a restore point* > **System Restore**, or run `rstrui.exe`. If Windows does not start: **Troubleshoot** > **Advanced options** > **System Restore**, in the recovery environment. It asks for the BitLocker recovery key, which is in Microsoft Entra ID or in Active Directory.

**What happens to the app when someone goes back to a restore point?**
It continues to work. The registry goes back too, so the engine no longer knows its newer restore points. It finds them again [by their names](Architecture#which-restore-points-are-its-own), and deletes nothing during about 10 hours of use, so that Intune can send the current policies first. If the restore point is older than the app or the policy, Intune sends them again.

**Does it delete the restore points of Windows Update or of other programs?**
No. It only deletes the ones that it created. But Windows deletes the oldest ones, of any origin, when the space is full.

**Can I have one every hour?**
Yes: *Every N hours*, with 1. Set a maximum number, and look at the disk usage on the pilot devices.

**What happens when the device is off at the scheduled time?**
The restore point is created when it comes back, only once.

**Can a user turn it off?**
Not without administrator rights.

**Can I create one now on all devices?**
Yes: [Create a restore point now](Policy-Reference#create-a-restore-point-now-on-demand).

**The restore points disappeared. Why?**
Usually the space was full. Most feature updates of Windows also delete them. See [troubleshooting](Troubleshooting#something-looks-wrong).

## The console

**Can the settings be in Portuguese in Intune?**
Yes. Import the [ADML in Portuguese](Intune-ADMX-Import#which-adml-to-choose).

**Is there a report of all devices?**
Yes, with [Remediations](Engine-Deployment-Options#remediations-report-and-repair), if you have the license. Without it, the app report says where it is installed, and the [events](Verifying-a-Device#events) can go to your monitoring tool.
