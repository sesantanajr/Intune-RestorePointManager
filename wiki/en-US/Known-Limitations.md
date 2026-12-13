**English** · [Português (Brasil)](Limitacoes-Conhecidas)

# Known limitations

* **Windows 10/11 client only.** System Restore does not exist on Windows Server; the CI validates installation and logic on Windows Server 2025, but restore point creation itself needs a client device. Try a pilot first.
* **Up to 15 minutes of delay** after the scheduled time (check interval).
* **Fast Startup**: *Shut down* is not a new boot; *at every startup* counts restarts and full boots.
* **Local time**: the schedule follows the device's time zone.
* **Windows space management**: when the reserved space is full, Windows deletes the oldest restore points of any origin, before retention would.
* **One ADML in Intune**: the portal shows either English or Portuguese, never both.
* **Not a backup**: restore points cover system files, drivers, programs and the registry, not user documents, and they live on the same disk.
* **AllSigned** execution policy by GPO blocks unsigned scripts even with `-ExecutionPolicy Bypass`.
* **Not tamper-proof** against local administrators.
