**English** · [Português (Brasil)](Solucao-de-Problemas)

# Troubleshooting

Start with `LastResult` and `LastMessage` in [Verifying a device](Verifying-a-Device#3-state).

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| Policy key missing | Profile not assigned to the device, or not synced yet | Check the assignment (device group); sync the device; see the profile state on the device page |
| `NotEnabled` | *Turn on scheduled restore points* is not **Enabled** | Enable it in the profile |
| Task missing | Engine not installed | Check the platform script status for the device; or use Remediations to self-repair |
| `Failed`, message mentions `SystemProtectionOff` | System Protection is off for the Windows drive | Enable the [System Protection policy](Policy-Reference#4-turn-on-system-protection-on-the-windows-drive), or turn it on in *System Properties* |
| `Failed`, message `SystemRestore.CreateRestorePoint returned <number>` (without the SystemProtectionOff hint) | Windows refused it: shadow storage too small, disk full or a VSS problem | Raise *Maximum disk usage*; free disk space; check that the `VSS` service is not disabled |
| `DisabledByWindowsPolicy` | `DisableSR` policy (Computer Configuration > Administrative Templates > System > System Restore > *Turn off System Restore*) | Remove that setting from other profiles/GPOs |
| Restore point at a different hour than expected | Device local time zone, device off at that time, or up to 15 minutes of delay | Expected: see [Frequency and schedule](Frequency-and-Schedule#precision) |
| Two restore points on the first day | First check after install plus the first scheduled slot | Expected, once |
| *At every startup* does not create after a shutdown | Fast Startup: shutdown is not a new boot | Use *Restart*, or disable Fast Startup by your own policy |
| Name shows a default date format | Invalid *Date format* or *Time format* | See the warning in the log and fix the format |
| Old restore points disappear | Windows deletes the oldest when the space is full (any origin), or retention removed the solution's own ones | Raise *Maximum disk usage* or *Maximum number kept* |
| Platform script shows *Failed* | Script ran without SYSTEM rights or in 32-bit, or the folder is locked | Check the script settings (*logged on credentials: No*, *64 bit: Yes*); read `Logs\Install.log` |
| Scripts blocked by execution policy | GPO `AllSigned` (`MachinePolicy` scope) | Sign the scripts with your code-signing certificate |

## Collect what support needs

```powershell
$o = "$env:TEMP\rpm-diag"; New-Item $o -ItemType Directory -Force | Out-Null
Get-ItemProperty HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager | Out-File "$o\policy.txt"
Get-ItemProperty HKLM:\SOFTWARE\Jornada365\RestorePointManager\State | Out-File "$o\state.txt"
Get-ComputerRestorePoint | Out-File "$o\restore-points.txt"
vssadmin list shadowstorage | Out-File "$o\shadowstorage.txt"
Copy-Item "$env:ProgramData\Jornada365\RestorePointManager\Logs\*" $o
Compress-Archive "$o\*" "$env:TEMP\rpm-diag.zip" -Force
```

Review the files before sharing them: they contain the device name.
