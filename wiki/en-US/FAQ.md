**English** · [Português (Brasil)](Perguntas-Frequentes)

# FAQ

**Is any software installed?**
No executable, service or driver. One PowerShell script in `%ProgramData%` and one scheduled task, both built-in Windows features.

**Why not only registry values?**
The registry stores settings; it cannot create anything on a schedule. Windows has no built-in policy that creates restore points periodically with a custom name. The task reads the policy and calls the System Restore API, so everything you configure still lives in the ADMX.

**Does it delete the restore points Windows Update creates?**
No. Retention only touches restore points the solution created and recorded.

**Can I have a restore point every hour?**
Yes (*Every N hours* = 1). The Windows 24-hour limit is lifted only for the engine's own call. Mind the disk space and set a retention.

**What happens on a device that is off at the scheduled time?**
It creates the restore point at the first check after it comes back, only once.

**Does it work with Windows 10/11 Home?**
Home devices are rarely enrolled in Intune, but the engine itself works where System Restore works.

**How much disk does it use?**
What *Maximum disk usage* allows (for example 10 % of the Windows drive). Restore points only store changes, so the real use is usually much lower.

**Can users see or change it?**
Users see the restore points in *System Restore*. They cannot change the policy or the engine without administrator rights.

**Does it slow the device?**
A check takes a second. Creating a restore point takes from a few seconds to a minute of disk activity, at most at the frequency you chose.

**Can I use it without Intune?**
Yes, with Group Policy: see [Group Policy deployment](Group-Policy-Deployment).

**Is the portal in Portuguese possible?**
Yes: upload `policies/intune-pt-BR/RestorePointManager.adml` in the ADML slot. See [Intune ADMX import](Intune-ADMX-Import#which-adml-to-upload).
