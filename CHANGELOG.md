# Changelog

## 1.0.0 - 2026-12-12

First version.

- `RestorePointManager.admx` with en-US and pt-BR ADML (plus `intune-pt-BR` for a Portuguese Intune UI):
  on/off, name template with date and time, frequency (every N hours, daily, weekly, monthly, at startup),
  System Protection and disk limit, retention, battery and recent-restore-point conditions.
- Engine `RestorePointManager.ps1` run by the built-in scheduled task `\Jornada365\RestorePointManager` as SYSTEM.
- `Install-RestorePointManager.ps1` (Intune platform script or remediation), `Detect-RestorePointManager.ps1`
  (Remediations detection and report), `Uninstall-RestorePointManager.ps1`.
- CI: ADMX/ADML consistency, PSScriptAnalyzer, Pester unit tests and an end-to-end install on Windows Server.
