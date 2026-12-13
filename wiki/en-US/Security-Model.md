**English** · [Português (Brasil)](Modelo-de-Seguranca)

# Security model

| Topic | Design |
| --- | --- |
| Identity | The task and the scripts run as `SYSTEM`. No user credentials are used or stored. |
| Configuration source | Only `HKLM\SOFTWARE\Policies\...`, writable by administrators, Intune and Group Policy. Standard users cannot change the policy. |
| Files | `%ProgramData%\Jornada365\RestorePointManager`: owner Administrators; SYSTEM and Administrators full control; Users read and execute; inheritance removed. A junction or symlink at that path is deleted before the folder is created, so the installer never writes through a redirected path. |
| Integrity | The installer verifies the SHA-256 of the engine after writing it. With Remediations, detection compares the hash on every run and reinstalls a modified engine. |
| Network | None. The engine does not download anything or call any service. |
| Inputs | Every policy value is validated (type, range, length, format) and falls back to the default when invalid. The name is cleaned of control characters and cut at 200 characters. |
| Deletion | Retention only deletes restore points whose sequence numbers the engine recorded when it created them. |
| Windows settings | The 24-hour restore point limit is changed only for the duration of one call and restored in a `finally` block. |

## Limits

* It is **not tamper-proof against local administrators**: an administrator can stop the task, edit the engine or delete restore points. Remediations will repair the engine on the next run.
* The scripts are not signed. In environments with an `AllSigned` execution policy, sign them with your own certificate.
* A restore point is not a backup and not a security control: malware with administrator rights can delete restore points.
