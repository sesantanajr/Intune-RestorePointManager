[English](Verifying-a-Device) · **Português (Brasil)**

# Conferindo um dispositivo

Execute os comandos em um Windows PowerShell **elevado** no dispositivo.

## 1. A política chegou

```powershell
Get-ItemProperty HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager
```

Deve aparecer `Enabled : 1` e os valores que você configurou. Se não aparecer nada, o perfil ainda não chegou (sincronize) ou o dispositivo não está no grupo atribuído. No Intune: **Devices** > o dispositivo > **Device configuration** mostra o estado do perfil.

## 2. O motor está instalado

```powershell
Get-ScheduledTask -TaskPath '\Jornada365\' -TaskName RestorePointManager | Get-ScheduledTaskInfo
Test-Path "$env:ProgramData\Jornada365\RestorePointManager\RestorePointManager.ps1"
```

`LastTaskResult`: 0 = a última execução terminou sem erro (seja qual for a decisão); 1 = o motor informou `Failed` ou `Error` (veja `LastResult`); 267011 = a tarefa ainda não rodou.

No Intune, o resultado do script por dispositivo fica em **Devices** > **Scripts and remediations** > **Platform scripts** > o script > **Device status**.

## 3. Estado

```powershell
Get-ItemProperty HKLM:\SOFTWARE\Jornada365\RestorePointManager\State
```

| Valor | Significado |
| --- | --- |
| `LastRun` | Última verificação |
| `LastResult` | O que foi decidido (tabela abaixo) |
| `LastMessage` | Detalhes do último resultado |
| `LastSatisfied` | Última vez em que o agendamento foi cumprido |
| `LastCreatedName` / `LastCreatedTime` / `LastCreatedSequence` | Último ponto criado pela solução |
| `OwnedSequences` | Números de sequência dos pontos que ela criou (usados pela retenção) |
| `AppliedMaxStoragePercent` | Último limite de disco aplicado |
| `EngineVersion`, `InstalledVersion`, `InstalledEngineSha256`, `InstalledAt` | Versão instalada |

### Valores de LastResult

| Valor | Significado | Ação |
| --- | --- | --- |
| `Created` | Um ponto foi criado agora | Nenhuma |
| `NotDue` | Nada devido ainda | Nenhuma |
| `NotEnabled` | A política *Ativar pontos de restauração agendados* não está habilitada neste dispositivo | Confira o perfil e a atribuição |
| `DisabledByWindowsPolicy` | A política do Windows *Desativar a Restauração do Sistema* (`DisableSR`) está ligada | Remova essa política, ou aceite que os pontos estão desligados |
| `WaitingForACPower` | Devido, mas na bateria com *Não criar na bateria* | Ligue o carregador |
| `SkippedRecentRestorePoint` | Outro ponto é mais novo que *Pular se houve um ponto nos últimos N minutos* | Nenhuma |
| `Failed` | O Windows recusou ou não criou | Leia `LastMessage`; veja [Solução de problemas](Solucao-de-Problemas) |
| `Error` | Erro inesperado no motor | Leia o log |

## 4. Pontos de restauração

```powershell
Get-ComputerRestorePoint | Sort-Object SequenceNumber | Format-Table SequenceNumber, CreationTime, Description
```

Ou abra o `rstrui.exe` (*Restauração do Sistema*) e marque *Mostrar mais pontos de restauração*.

## Log

`%ProgramData%\Jornada365\RestorePointManager\Logs\RestorePointManager.log` (rotacionado em 1 MB, uma cópia `.1`). O instalador grava `Install.log` na mesma pasta.

```powershell
Get-Content "$env:ProgramData\Jornada365\RestorePointManager\Logs\RestorePointManager.log" -Tail 30
```

## Eventos

Visualizador de Eventos > **Logs do Windows** > **Aplicativo**, origem **RestorePointManager**:

| ID | Nível | Significado |
| --- | --- | --- |
| 1000 | Informação | Ponto criado |
| 1001 | Erro | Ponto não criado |
| 1002 | Informação | Ponto removido pela retenção |
| 1003 | Informação | Pulado por causa de um ponto recente |

```powershell
Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'RestorePointManager' } -MaxEvents 20
```

## Criar um agora

Ignora o agendamento e as condições (a política ainda precisa estar habilitada) e aplica as regras de nome e retenção:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$env:ProgramData\Jornada365\RestorePointManager\RestorePointManager.ps1" -Force
```

Ou execute a tarefa: `Start-ScheduledTask -TaskPath '\Jornada365\' -TaskName RestorePointManager` (segue o agendamento).
