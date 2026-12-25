**English** · [Português (Brasil)](Limitacoes-Conhecidas)

# Known limitations

## What was tested, and where

For every change, [GitHub Actions](https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml) installs the real packages on two real systems, uses them and breaks things on purpose. A release only comes out when everything passes.

| What | Windows 11 Enterprise 25H2, ARM64 | Windows Server 2025, x64 |
| --- | --- | --- |
| Install, repair, update and uninstall | Yes | Yes |
| An update that fails in the middle puts the old version back | Yes | Yes |
| Replacing version 1.0 | Yes, with its schedule and its restore points | Yes |
| Permissions, and links planted in `ProgramData` | Yes | Yes |
| Creating and listing restore points | Yes, with the ARM64 program and with the x64 program | Windows Server has none |
| Exact time, on demand, 24-hour limit, interrupted creation, waiting for free space | Yes | |
| After someone goes back to a restore point | Yes: with the registry taken from inside a real restore point, and with a real System Restore up to the restart that it asks for | |
| Turning on System Protection, limit of disk usage, maximum number | Yes | |

The schedule, the names, the limits, the back-off and the reading of the policies also have unit tests, which do not depend on Windows. One of them simulates two years of a laptop that fails, is turned off in the middle of a creation and sometimes goes back to a restore point.

**What the tests do not cover:** Windows 11 on an x64 processor (GitHub has no such device, so the x64 program creates its restore points on the ARM64 one), Windows 10, Fast Startup (only its detection was checked by hand, on a Windows 11 x64 device), a whole system restore with its restart, the upload to a real Intune tenant, and Group Policy. Always start with a pilot group.

If the Intune admin center does not accept the `.intunewin` file, make your own from the MSI with the [Microsoft Win32 Content Prep Tool](https://github.com/microsoft/Microsoft-Win32-Content-Prep-Tool), and please [open an issue](https://github.com/sesantanajr/Intune-RestorePointManager/issues). The portal may also warn that the package was made with an older version of the tool. This has no effect.

## Limits of System Restore

- **It is not a backup.** Restore points have system files, drivers, programs and the registry, on the same disk. They do not have the documents of the user.
- **Windows deletes restore points on its own**: the oldest ones when the space is full, and usually all of them in a feature update.
- **Old restore points may be refused.** Windows 11 version 24H2 and later only go back to restore points that [pass security checks](https://learn.microsoft.com/windows/win32/sr/restoring-the-system). A restore point that is older than 60 days may not pass.
- **Only the Windows drive.** Other drives are not included.
- **Windows Server has no System Restore**, and 32-bit Windows is not supported.
- **Point-in-time restore shares the space.** This newer feature of Windows 11 has its own [limit of disk usage](https://learn.microsoft.com/windows/configuration/point-in-time-restore), and it is the same limit that this solution sets. If you use both, set *Maximum disk usage* to 0 here and configure it only there.

## Limits of this solution

- **The device is not woken up.** A restore point that was due while the device was asleep or off is created when it comes back.
- **Times are local.** 12:00 is the noon of each device.
- **Some restore points can be left behind.** After the device is turned off during a creation, or after someone goes back to a restore point, the engine finds its restore points again [by their names](Architecture#which-restore-points-are-its-own). The ones that it does not recognize stay until Windows deletes them.
- **A return from the recovery environment can go unnoticed.** In the hours after someone goes back to a restore point, the engine deletes nothing, because [the policy goes back too](Architecture#which-restore-points-are-its-own). From the recovery environment, Windows may leave no sign that it went back. Then old and lower limits can delete restore points before Intune sends the current ones.
- **Not proof against administrators.** Whoever administers the device can stop it or delete restore points.
- **Not signed.** See [what this means](Security-Model#the-program-is-not-signed).
- **One language per tenant.** Intune keeps one ADML for each ADMX. The program, its log and its events are in English.
- **The name uses English month names**, in every Windows language. See [date and time formats](Restore-Point-Name#date-and-time-formats).
