**English** · [Português (Brasil)](Arquitetura)

# Architecture

![The Intune profile writes the policy to the registry, the Win32 app installs a scheduled task, the task runs the engine, and the engine calls System Restore](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/architecture-en.png)

## The parts

| Part | Where | What it does |
| --- | --- | --- |
| ADMX and ADML | Intune, or the Central Store of Group Policy | Describe the policies to the console |
| Policy | `HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager` | The only configuration of the engine. Intune or Group Policy writes it. |
| Engine | `C:\Program Files\Jornada365\RestorePointManager\RestorePointManager.exe` | Reads the policy, decides, creates the restore point, deletes its old ones and exits |
| Scheduled task | `\Jornada365\Restore Point Manager` | Runs the engine as SYSTEM, 5 minutes after Windows starts and every 15 minutes |
| State | `HKLM\SOFTWARE\Jornada365\RestorePointManager\State` | What the engine must remember, and what [reports read](Verifying-a-Device#values-for-scripts-and-inventory) |
| Log | `%SystemRoot%\Logs\RestorePointManager` | What happened, up to 2 MB |
| Events | Application log, source `RestorePointManager` | [Events 1000 to 1007](Verifying-a-Device#events) |

## Why a scheduled task and not a service

Windows has policies to turn System Restore off, but none that creates restore points on a schedule with a name of your choice. Something has to run on the device.

A service would stay in memory all day to work for a few seconds. The task takes milliseconds in each check, and Windows already takes care of starting it, limiting its time and never running it twice. The task has no settings of its own: when the policy changes, the next check follows it.

## What each check decides

![Decision flow of the engine](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/decision-flow-en.png)

1. **Clean up.** If the last run was interrupted while it created a restore point, it puts the setting of Windows back. If version 1.0 is on the device, it removes it.
2. **Is it on?** Without the policy it ends here, and also on Windows Server or when a Windows policy turns System Restore off.
3. **Is a restore point due?** On demand first, then the [schedule](Frequency-and-Schedule). If one is due in the next minutes, the engine waits for it.
4. **Is this a good moment?** It waits 5 minutes after a start of Windows, for Windows Installer, for AC power and for free space, and it waits longer after each failure.
5. **Is there one already?** If its own restore point for this time is already there, it only adds it to its list. If the policy says so, a recent restore point of any origin also counts.
6. **Create.** It turns System Protection on and sets the disk limit when the policy asks for it, and calls the System Restore API of Windows (`SRSetRestorePointW`).
7. **Verify.** Windows can answer *success* without creating anything, and it shows a new restore point only a second or two later. The engine looks for it for up to 5 minutes, and only then reports `Created`, or a failure.
8. **Apply the limits.** It deletes old restore points, but only its own, and corrects the disk limit. It also does this after a change of the policy and every 6 hours, even while a restore point waits.

## Which restore points are its own

After each creation the engine records the sequence number, the time and the name of the restore point. It only deletes a restore point when all three are the same. The number alone is not enough, because Windows can start counting again. And if a restore point of another program has the same number, both stay, because Windows deletes by number.

This list can miss some restore points: the device was turned off during a creation, Windows was slow to show the new one, the app was installed again, or someone went back to a restore point, which also takes the registry back. So before it creates or deletes a restore point, the engine looks for others that have the type of the policy and exactly the name that the policy gives for the moment of their creation. It adds them to the list, and if one of them is the one that is due, it does not create another.

It cannot recognize the ones from `create --name`, the ones whose name [does not have the hour and the minutes](Restore-Point-Name#keep-the-time-in-the-name), and the ones that would get another name or type today, because the policy, the name of the device or its time zone changed since then. When the list misses one of these, it stays on the device, but does not count for the maximum number and age.

After someone goes back to a restore point, the policy in the registry can be old too. When the engine notices this, it deletes nothing in the next 40 checks, which are about 10 hours of use, so that Intune can send the current policy first. During this time it can raise the disk limit but does not lower it, because with less space Windows deletes the oldest restore points. Windows itself removes this limit when someone asks it to go back, so `diagnose` can show *no limit* in these hours. The same happens when a new installation finds older restore points.

When it replaces version 1.0, it recognizes the restore points of that version in the same way, by their names. It does not use the list of version 1.0, which only has sequence numbers.

## The 24-hour limit

Windows ignores a new restore point when the last one is less than 24 hours old, and still answers that everything went well. The limit is the value `SystemRestorePointCreationFrequency`, in `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore`.

The engine saves the original value, sets it to 0, creates the restore point and puts the original back. If the device is turned off in the middle, the next run repairs it. This way Windows Update and the installers of other programs keep the limit that they always had.

## One at a time

Only one instance works at a time. The others see a locked file in the log folder, which only administrators can open. The engine does not hold the lock while it waits for a scheduled time, so `create` always works.
