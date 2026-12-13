# Intune Restore Point Manager

**English** | [Português (Brasil)](README.pt-BR.md)

Scheduled Windows System Restore points on Microsoft Intune managed devices, configured **only through an
ADMX/ADML policy** (Imported Administrative templates) or Group Policy.

- Restore point name with **prefix + date + time** in the format you choose (`Intune - 2026-12-12 14:30`).
- **Frequency**: every N hours, daily, weekly, monthly or at every startup, with catch-up when the device was off.
- Turns **System Protection** on for the Windows drive and limits its disk usage (optional).
- **Retention**: deletes only old restore points created by this solution, never the Windows ones.
- **No third-party software**: Windows PowerShell 5.1, Task Scheduler, WMI (`SystemRestore`), `vssadmin` and
  `srclient.dll`, all built into Windows.

## How it works

```text
Intune (Imported Administrative templates)
   │  writes the policy to the registry
   ▼
HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager   ← the only configuration source
   │  read every 15 min and 5 min after startup
   ▼
Scheduled task \Jornada365\RestorePointManager (SYSTEM)
   └─ %ProgramData%\Jornada365\RestorePointManager\RestorePointManager.ps1
        ├─ decides whether a restore point is due (frequency, battery, recent restore point)
        ├─ SystemRestore.CreateRestorePoint (native WMI) with the resolved name
        ├─ writes the state to HKLM\SOFTWARE\Jornada365\RestorePointManager\State
        └─ log in ...\Logs and events in the Application log (source RestorePointManager)
```

**Why a scheduled task?** Windows has no registry value that creates restore points on a schedule with a
custom name: the registry only stores settings. Something has to read the policy and call the System
Restore API, and the most native way is a built-in Windows scheduled task running the built-in Windows
PowerShell. The task has no settings of its own: everything comes from the ADMX, and changing the policy in
Intune changes the behavior at the next check.

**Windows 24-hour limit.** By default Windows skips a restore point if another one is less than 24 hours old
(`SystemRestorePointCreationFrequency`, 1440 min). The engine sets it to 0 only during its own call and
restores the original value right after, so installers and Windows Update keep the default behavior.

## Contents

| Path | Purpose |
| --- | --- |
| `policies/RestorePointManager.admx` | Policy definitions (self-contained, no `Windows.admx` dependency) |
| `policies/en-US/RestorePointManager.adml` | English strings (Group Policy and Intune) |
| `policies/pt-BR/RestorePointManager.adml` | Portuguese strings (Group Policy Central Store) |
| `policies/intune-pt-BR/RestorePointManager.adml` | Same pt-BR ADML, to upload to Intune for a Portuguese UI |
| `scripts/Install-RestorePointManager.ps1` | Installs/updates the engine (Intune platform script or remediation) |
| `scripts/Detect-RestorePointManager.ps1` | Remediations detection script, also a status report |
| `scripts/Uninstall-RestorePointManager.ps1` | Removes the engine (keeps existing restore points) |
| `src/` | Engine and template sources; `python3 tools/build.py` generates `scripts/` |

## Deploying with Intune

### 1. Import the ADMX

1. [Intune admin center](https://intune.microsoft.com) > **Devices** > **Configuration** > **Import ADMX** tab > **Import**.
2. ADMX file: `policies/RestorePointManager.admx`.
3. ADML file: `policies/en-US/RestorePointManager.adml` (English UI) **or**
   `policies/intune-pt-BR/RestorePointManager.adml` (Portuguese UI). The Intune import accepts a single ADML,
   in the en-US slot; its content may be in another language.
4. Wait for the **Available** status.

### 2. Create the profile

1. **Devices** > **Configuration** > **Create** > **New policy** > **Windows 10 and later** > **Templates** >
   **Imported Administrative templates (Preview)**.
2. Under **Computer Configuration** > **Jornada 365** > **Restore Point Manager**, configure:

| Policy | Example |
| --- | --- |
| Turn on scheduled restore points | **Enabled** (required) |
| Restore point name | Template `Intune - {DATE} {TIME}`, date `yyyy-MM-dd`, time `HH:mm` |
| Restore point frequency | Daily, `12:00` (or weekly/monthly/every N hours/at every startup) |
| Turn on System Protection on the Windows drive | Enabled, maximum usage `10` % |
| Maximum number of restore points kept | `10` (0 = no limit) |
| Conditions for creating restore points | Not on battery; skip if a restore point exists from the last `60` min |

3. Assign it to a device group.

### 3. Install the engine (pick one)

**Option A, platform script (any Intune license)**: **Devices** > **Scripts and remediations** >
**Platform scripts** > **Add** > **Windows 10 and later**:

- Script: `scripts/Install-RestorePointManager.ps1`
- Run this script using the logged on credentials: **No** (runs as SYSTEM)
- Enforce script signature check: **No**
- Run script in 64 bit PowerShell Host: **Yes**
- Assign it to the same group as the profile.

**Option B, Remediations (requires Windows Enterprise E3/E5 or equivalent)**: **Devices** >
**Scripts and remediations** > **Remediations** > **Create**:

- Detection script: `scripts/Detect-RestorePointManager.ps1`
- Remediation script: `scripts/Install-RestorePointManager.ps1`
- Run with logged-on credentials: **No**; signature check: **No**; 64-bit PowerShell: **Yes**
- Schedule: daily. Detection reinstalls the engine if it is missing, modified or outdated, and the
  **Pre-remediation detection output** column shows the last result and the last restore point created.

Order does not matter: without the policy the engine does nothing (`NotEnabled`); without the engine the
policy only sits in the registry.

## Restore point name

| Placeholder | Value |
| --- | --- |
| `{DATE}` or `{DATA}` | Date in **Date format** |
| `{TIME}` or `{HORA}` | Time in **Time format** |
| `{COMPUTER}` or `{COMPUTADOR}` | Device name |

Formats are .NET custom format strings applied with the invariant culture (`/` and `:` are kept literally).
If the template has no date/time placeholder, date and time are appended so that every name is unique.

| Template | Date | Time | Result |
| --- | --- | --- | --- |
| `Intune - {DATE} {TIME}` | `yyyy-MM-dd` | `HH:mm` | `Intune - 2026-12-12 14:30` |
| `IT {COMPUTER} {DATE} {TIME}` | `dd-MM-yy` | `HH'h'mm` | `IT PC-0042 12-12-26 14h30` |
| `Before maintenance` | `yyyy-MM-dd` | `HH:mm` | `Before maintenance 2026-12-12 14:30` |

## Registry values

Key: `HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager`

| Value | Type | Default (not configured) | Meaning |
| --- | --- | --- | --- |
| `Enabled` | DWORD | 0 | 1 = create restore points |
| `NameTemplate` | SZ | `Intune - {DATE} {TIME}` | Name template |
| `DateFormat` / `TimeFormat` | SZ | `yyyy-MM-dd` / `HH:mm` | Formats |
| `RestorePointType` | DWORD | 12 | 12 = system settings change, 0 = application install |
| `Frequency` | DWORD | 2 | 1 = every N hours, 2 = daily, 3 = weekly, 4 = monthly, 5 = at every startup |
| `IntervalHours` | DWORD | 24 | 1-720 |
| `TimeOfDay` | SZ | `12:00` | Local HH:mm |
| `DayOfWeek` | DWORD | 1 | 0 = Sunday ... 6 = Saturday |
| `DayOfMonth` | DWORD | 1 | 1-31 (last day in shorter months) |
| `CreateAtStartup` | DWORD | 0 | 1 = also at every startup |
| `EnsureSystemProtection` | DWORD | 0 | 1 = turn System Protection on |
| `MaxStoragePercent` | DWORD | 0 | 1-100 % of the drive; 0 = do not change |
| `MaxRestorePoints` | DWORD | 0 | 0-64; 0 = no limit |
| `SkipOnBattery` | DWORD | 0 | 1 = wait for AC power |
| `SkipIfRecentMinutes` | DWORD | 0 | 0-10080 |

## Checking a device

- Restore points: `rstrui.exe` or `Get-ComputerRestorePoint`.
- State: `Get-ItemProperty HKLM:\SOFTWARE\Jornada365\RestorePointManager\State`
  (`LastResult`, `LastMessage`, `LastRun`, `LastCreatedName`, `LastCreatedTime`).
- Log: `%ProgramData%\Jornada365\RestorePointManager\Logs\RestorePointManager.log`.
- Events: Event Viewer > Windows Logs > Application, source `RestorePointManager`
  (1000 created, 1001 failed, 1002 removed by retention, 1003 skipped because of a recent restore point).
- Create one now, ignoring the schedule:
  `powershell -ExecutionPolicy Bypass -File "$env:ProgramData\Jornada365\RestorePointManager\RestorePointManager.ps1" -Force`

`LastResult` values: `Created`, `NotDue`, `NotEnabled`, `WaitingForACPower`, `SkippedRecentRestorePoint`,
`DisabledByWindowsPolicy` (System Restore turned off by the Windows `DisableSR` policy) and `Failed`
(Windows refused the restore point; see `LastMessage`, usually System Protection off).

## Known limitations

- **Windows 10/11 client only.** System Restore does not exist on Windows Server.
- **Up to 15 minutes of precision**: the engine checks every 15 minutes.
- **Fast Startup**: "Shut down" with Fast Startup is not a new boot; "at every startup" only counts restarts
  and full boots.
- An **AllSigned execution policy set by GPO** (`MachinePolicy`) blocks unsigned scripts even with
  `-ExecutionPolicy Bypass`; sign the scripts in that case.
- A restore point **is not a backup**: it covers system files, drivers, programs and the registry, not user files.
- Validated in CI on Windows Server 2025: install, ACL, task as SYSTEM, detection, uninstall and the schedule
  and naming logic. Actual restore point creation needs Windows 10/11 client: try a pilot device before
  widening the assignment.

## Development

```bash
python3 tools/build.py            # generates scripts/ from src/
python3 tools/build.py --check    # CI: fails when scripts/ is out of date
python3 -m unittest discover -s tests -v
```

```powershell
Invoke-Pester .\tests\RestorePointManager.Tests.ps1 -Output Detailed   # unit tests
Invoke-Pester .\tests\Install.E2E.Tests.ps1 -Output Detailed           # changes the machine; run as administrator
```

## License

MIT. Sérgio Sant'Ana Júnior / Jornada 365.
