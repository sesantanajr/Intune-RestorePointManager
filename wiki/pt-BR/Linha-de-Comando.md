[English](Command-Line) · **Português (Brasil)**

# Linha de comando

As políticas fazem tudo. A linha de comando é para suporte e para scripts. As mensagens do programa são em inglês.

```text
RestorePointManager <comando> [opções]
```

| Comando | O que faz | Prompt elevado |
| --- | --- | --- |
| [`status`](#status) | Mostra a política, o último e o próximo ponto e a saúde | Não |
| [`diagnose`](#diagnose) | Confere tudo que um ponto precisa e sugere correções | Sim, para todas as verificações |
| [`list`](#list) | Lista os pontos do dispositivo | Sim |
| [`create`](#create) | Cria um ponto agora | Sim |
| [`detect`](#detect) | Uma linha e um código de saída, para scripts | Não |
| [`run`](#run) | Faz o que a tarefa agendada faz | Sim |

O programa fica em `C:\Program Files\Jornada365\RestorePointManager` e não está no `PATH`. No PowerShell:

```powershell
$rpm = "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe"
& $rpm status
```

## status

```text
Restore Point Manager 2.0.0

Health              Healthy
Policy              every day at 12:00
Last restore point  Intune - 24/12/2026 12:00 (2026-12-24 12:00:01)
Next restore point  2026-12-25 12:00:00
Last result         Created (2026-12-24 12:00:12)
                    Restore point "Intune - 24/12/2026 12:00" created (sequence 13).
Last check          2026-12-24 14:30:00
Created here        8 restore points still on this device
Windows             Windows 11 Enterprise 25H2 (26200.10251)
```

Se a política tiver valores inválidos, eles aparecem aqui com o motivo. Os [resultados](Conferindo-um-Dispositivo#resultados) estão explicados em outra página.

## diagnose

Cada linha é uma verificação. As que têm um problema dizem como corrigir:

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
[FAIL] Last result         Restore point "Intune - 24/12/2026 12:00" was not created: … (failures in a row: 3)
                           Fix: Correct the items above; the next attempt is automatic.

Log: C:\Windows\Logs\RestorePointManager\RestorePointManager.log
```

`OK` está bem, `WARN` merece um olhar e `FAIL` precisa ser corrigido. O nome em inglês da política do exemplo corresponde a [Ativar a Proteção do Sistema na unidade do Windows](Referencia-das-Politicas#ativar-a-proteção-do-sistema-na-unidade-do-windows).

## list

```text
Sequence  Created              Here  Type                   Name
10        2026-12-22 12:00:01  yes   Settings change        Intune - 22/12/2026 12:00
11        2026-12-23 09:41:17  no    Windows Update         Windows Update
12        2026-12-23 12:00:01  yes   Settings change        Intune - 23/12/2026 12:00
13        2026-12-24 12:00:01  yes   Settings change        Intune - 24/12/2026 12:00
```

*Here* diz se foi o Restore Point Manager que criou o ponto. Só esses são apagados pelos [limites](Referencia-das-Politicas#quantidade-máxima-de-pontos-mantidos).

## create

```powershell
& $rpm create
& $rpm create --name "Antes do driver novo"
```

```text
Restore point "Antes do driver novo 24/12/2026 14:35" created (sequence 14).
```

- Funciona a qualquer hora, mesmo sem a política, e não muda o agendamento. Se houver uma política, valem o limite de disco, a quantidade e a idade máximas dela.
- O nome aceita os mesmos [marcadores](Nome-do-Ponto-de-Restauracao#marcadores). A data e a hora são acrescentadas quando o nome não tem nenhuma das duas.
- Leva alguns segundos: ele só termina quando o Windows mostra o novo ponto.

## detect

```text
Healthy | 2.0.0 | Result: Created | Last check: 2026-12-24 14:30:00 | Last restore point: Intune - 24/12/2026 12:00 (2026-12-24 12:00:01)
```

O código de saída é 0, ou 1 quando alguém deve olhar o dispositivo. O significado de cada palavra está em [Remediations](Opcoes-de-Instalacao-do-Motor#remediations-relatório-e-reparo).

## run

Cria um ponto se estiver na hora, e espera quando ele está previsto para os próximos 14 minutos. Use para ver no prompt o que a tarefa agendada faria.

## JSON

`status`, `list` e `diagnose` aceitam `--json`:

```powershell
$status = & $rpm status --json | ConvertFrom-Json
$status.health
$status.lastRestorePoint.name

& $rpm list --json | ConvertFrom-Json | Where-Object createdHere
```

| Comando | Campos |
| --- | --- |
| `status` | `version`, `windows`, `health`, `policyEnabled`, `schedule`, `policyWarnings`, `lastCheck`, `lastResult`, `lastResultTime`, `lastMessage`, `lastRestorePoint` (`name`, `time`, `sequence`), `nextRestorePoint`, `restorePointsCreatedHere`, `consecutiveFailures` |
| `list` | Uma lista com `sequence`, `name`, `time`, `type`, `createdHere` |
| `diagnose` | Uma lista com `check`, `status`, `detail`, `fix` |

Os horários estão em ISO 8601, com o fuso. A saída é em UTF-8: se os acentos aparecerem errados, execute antes `[Console]::OutputEncoding = [Text.Encoding]::UTF8`.

## Códigos de saída

| Código | Significado |
| --- | --- |
| 0 | Feito, ou saudável |
| 1 | Falhou, ou há um problema |
| 2 | Comando ou opção desconhecida |
| 5 | Precisa de um prompt elevado |
