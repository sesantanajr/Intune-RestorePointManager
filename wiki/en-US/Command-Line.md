**English** · [Português (Brasil)](Linha-de-Comando)

# Command line

The policies do everything. The command line is for support and for scripts.

```text
RestorePointManager <command> [options]
```

| Command | What it does | Elevated prompt |
| --- | --- | --- |
| [`status`](#status) | Shows the policy, the last and next restore points and the health | No |
| [`diagnose`](#diagnose) | Checks everything a restore point needs and suggests fixes | Yes, for all checks |
| [`list`](#list) | Lists the restore points of the device | Yes |
| [`create`](#create) | Creates a restore point now | Yes |
| [`detect`](#detect) | One line and an exit code, for scripts | No |
| [`run`](#run) | Does what the scheduled task does | Yes |

The program is in `C:\Program Files\Jornada365\RestorePointManager` and is not in the `PATH`. In PowerShell:

```powershell
$rpm = "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe"
& $rpm status
```

## status

```text
Restore Point Manager 2.0.0

Health              Healthy
Policy              every day at 12:00
Last restore point  Intune - 2026-12-24 12:00 (2026-12-24 12:00:01)
Next restore point  2026-12-25 12:00:00
Last result         Created (2026-12-24 12:00:12)
                    Restore point "Intune - 2026-12-24 12:00" created (sequence 13).
Last check          2026-12-24 14:30:00
Created here        8 restore points still on this device
Windows             Windows 11 Enterprise 25H2 (26200.10251)
```

If the policy has values that are not valid, they appear here with the reason. The [results](Verifying-a-Device#results) are explained in another page.

## diagnose

Each line is a check. The ones with a problem say how to fix it:

```text
Restore Point Manager 2.0.0

[OK  ] Windows             Windows 11 Enterprise 25H2 (26200.10251)
[OK  ] Policy              Enabled, every day at 12:00.
[OK  ] Scheduled task      Ready. Last run: 2026-12-24 14:30:00. Next: 2026-12-24 14:45:00.
[FAIL] System Protection   Off for the Windows drive.
                           Fix: Enable the policy "Turn on System Protection on the Windows drive".
[OK  ] Free space          121.4 GB
[OK  ] Storage             1.9 GB used, limit 23.7 GB (10%).
[WARN] Restore points      None yet.
[FAIL] Last result         Restore point "Intune - 2026-12-24 12:00" was not created: … (failures in a row: 3)
                           Fix: Correct the items above; the next attempt is automatic.

Log: C:\Windows\Logs\RestorePointManager\RestorePointManager.log
```

`OK` is fine, `WARN` deserves a look, and `FAIL` must be fixed.

## list

```text
Sequence  Created              Here  Type                   Name
10        2026-12-22 12:00:01  yes   Settings change        Intune - 2026-12-22 12:00
11        2026-12-23 09:41:17  no    Windows Update         Windows Update
12        2026-12-23 12:00:01  yes   Settings change        Intune - 2026-12-23 12:00
13        2026-12-24 12:00:01  yes   Settings change        Intune - 2026-12-24 12:00
```

*Here* says whether Restore Point Manager created it. Only those are deleted by the [limits](Policy-Reference#maximum-number-of-restore-points-kept).

## create

```powershell
& $rpm create
& $rpm create --name "Before the new driver"
```

```text
Restore point "Before the new driver 2026-12-24 14:35" created (sequence 14).
```

- It works at any time, also without the policy, and does not change the schedule. If there is a policy, its disk limit, maximum number and age apply.
- The name accepts the same [placeholders](Restore-Point-Name#placeholders). Date and time are added when the name has none.
- It takes some seconds: it only ends when Windows shows the new restore point.

## detect

```text
Healthy | 2.0.0 | Result: Created | Last check: 2026-12-24 14:30:00 | Last restore point: Intune - 2026-12-24 12:00 (2026-12-24 12:00:01)
```

The exit code is 0, or 1 when someone should look at the device. The meaning of each word is in [Remediations](Engine-Deployment-Options#remediations-report-and-repair).

## run

Creates a restore point if one is due, and waits when it is due in the next 14 minutes. Use it to see in the prompt what the scheduled task would do.

## JSON

`status`, `list` and `diagnose` accept `--json`:

```powershell
$status = & $rpm status --json | ConvertFrom-Json
$status.health
$status.lastRestorePoint.name

& $rpm list --json | ConvertFrom-Json | Where-Object createdHere
```

| Command | Fields |
| --- | --- |
| `status` | `version`, `windows`, `health`, `policyEnabled`, `schedule`, `policyWarnings`, `lastCheck`, `lastResult`, `lastResultTime`, `lastMessage`, `lastRestorePoint` (`name`, `time`, `sequence`), `nextRestorePoint`, `restorePointsCreatedHere`, `consecutiveFailures` |
| `list` | A list with `sequence`, `name`, `time`, `type`, `createdHere` |
| `diagnose` | A list with `check`, `status`, `detail`, `fix` |

Times are in ISO 8601, with the time zone. The output is in UTF-8: if accents look wrong, run `[Console]::OutputEncoding = [Text.Encoding]::UTF8` first.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Done, or healthy |
| 1 | It failed, or there is a problem |
| 2 | Unknown command or option |
| 5 | It needs an elevated prompt |
