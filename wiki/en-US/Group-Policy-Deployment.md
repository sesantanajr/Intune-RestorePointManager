**English** · [Português (Brasil)](Implantacao-por-GPO)

# Group Policy deployment

The same ADMX works in Active Directory Group Policy.

1. Copy the templates to the Central Store:
   * `policies/RestorePointManager.admx` → `\\<domain>\SYSVOL\<domain>\Policies\PolicyDefinitions\`
   * `policies/en-US/RestorePointManager.adml` → `...\PolicyDefinitions\en-US\`
   * `policies/pt-BR/RestorePointManager.adml` → `...\PolicyDefinitions\pt-BR\` (optional, Portuguese editors)
2. In the Group Policy Management Console, edit a GPO linked to the computers' OU: **Computer Configuration** > **Policies** > **Administrative Templates** > **Jornada 365** > **Restore Point Manager**.
3. Configure the policies as described in the [Policy reference](Policy-Reference).
4. Install the engine with a computer **startup script** (PowerShell tab) that runs `Install-RestorePointManager.ps1`, or with your software distribution tool, as SYSTEM, in 64-bit.

Do not use `policies/intune-pt-BR/` in the Central Store: it is a copy of the pt-BR ADML only for the Intune upload slot.

## Local test without a domain

On a single device you can write the policy values directly (elevated PowerShell) to try the engine:

```powershell
$k = 'HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager'
New-Item $k -Force | Out-Null
New-ItemProperty $k -Name Enabled -Value 1 -PropertyType DWord -Force | Out-Null
New-ItemProperty $k -Name EnsureSystemProtection -Value 1 -PropertyType DWord -Force | Out-Null
New-ItemProperty $k -Name MaxStoragePercent -Value 10 -PropertyType DWord -Force | Out-Null
```

Values written by hand are overwritten the next time Intune or Group Policy applies a policy to that key.
