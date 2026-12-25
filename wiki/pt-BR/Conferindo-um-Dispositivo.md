[English](Verifying-a-Device) · **Português (Brasil)**

# Conferindo um dispositivo

Abra um PowerShell elevado no dispositivo e deixe o caminho do programa à mão:

```powershell
$rpm = "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe"
```

| Pergunta | Comando |
| --- | --- |
| Funciona? Quando é o próximo ponto? | `& $rpm status` |
| O que está errado e como corrigir? | `& $rpm diagnose` |
| Quais pontos o dispositivo tem? | `& $rpm list` |
| Ele consegue criar um agora? | `& $rpm create` |

A página [linha de comando](Linha-de-Comando) tem um exemplo de cada um. O programa, o log e os eventos são em inglês.

## Resultados

O `status` mostra a saúde do dispositivo e o resultado da última verificação. Os dois também estão no registro e no relatório das [Remediations](Opcoes-de-Instalacao-do-Motor#remediations-relatório-e-reparo).

| Saúde | Resultado | Significado | O que fazer |
| --- | --- | --- | --- |
| `Healthy` | `Created` | A última coisa que ele fez foi criar um ponto | Nada |
| `Healthy` | `NotDue` | Ainda não está na hora de um ponto | Nada |
| `Healthy` | `SkippedRecentRestorePoint` | Já havia um ponto recente, então o agendado foi pulado | Nada |
| `Waiting` | `WaitingForACPower` | Está na hora de um ponto, mas o dispositivo está na bateria | Ligue na tomada |
| `Waiting` | `WaitingForDiskSpace` | Está na hora de um ponto, mas a unidade tem menos do que o espaço livre mínimo | Libere espaço ou diminua o mínimo |
| `Off` | `NotEnabled` | A política *Ativar pontos de restauração agendados* não está habilitada no dispositivo | Confira o perfil e a atribuição |
| `Off` | `DisabledByWindowsPolicy` | A política do Windows *Desativar a Restauração do Sistema* está habilitada | Tire-a do outro perfil ou da GPO |
| `Off` | `NotSupported` | O Windows Server não tem Restauração do Sistema | Tire o servidor do grupo |
| `Failing` | `Failed` | O Windows recusou o ponto | Execute o `diagnose` |
| `Failing` | `Error` | Algo inesperado aconteceu no motor | Execute o `diagnose` e veja o log |

## Pontos de restauração

`& $rpm list` mostra todos os pontos do dispositivo e quais foram criados pelo Restore Point Manager. O usuário vê a mesma lista na *Restauração do Sistema* (`rstrui.exe`), em **Mostrar mais pontos de restauração**.

## Eventos

Ficam no log **Aplicativo**, com a origem **RestorePointManager**. A ação **Collect diagnostics** do Intune também traz esse log.

| ID | Nível | Significado |
| --- | --- | --- |
| 1000 | Informação | Um ponto foi criado |
| 1001 | Erro | Um ponto não foi criado, e por quê |
| 1002 | Informação | Um ponto foi apagado por um dos limites |
| 1003 | Informação | Um ponto foi pulado, porque há um recente |
| 1004 | Informação | A Proteção do Sistema estava desligada e foi ligada |
| 1005 | Aviso | A Restauração do Sistema não está disponível: Windows Server, ou desligada por política |
| 1006 | Aviso | Um ponto está esperando espaço livre |
| 1007 | Informação | A versão 1.0 foi encontrada e removida |

```powershell
Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'RestorePointManager' } -MaxEvents 20
```

Os eventos 1005 e 1006 são gravados uma vez, quando a condição começa, e não a cada verificação.

## Log

`%SystemRoot%\Logs\RestorePointManager\RestorePointManager.log`. Ao chegar a 1 MB ele vira `RestorePointManager.log.1`, então os dois nunca usam mais de 2 MB.

```powershell
Get-Content "$env:SystemRoot\Logs\RestorePointManager\RestorePointManager.log" -Tail 30 -Encoding utf8
```

Normalmente ele só tem o que aconteceu: pontos criados, pulados, apagados ou com falha, e mudanças da política. Para ver o que cada verificação decidiu, habilite [Gravar um log detalhado](Referencia-das-Politicas#gravar-um-log-detalhado).

## Política

```powershell
Get-ItemProperty HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager
```

`Enabled` precisa ser 1. Não há nada lá? O perfil ainda não chegou ao dispositivo, ou o dispositivo não está no grupo dele.

## Tarefa agendada

`\Jornada365\Restore Point Manager` no Agendador de Tarefas. Executa como SYSTEM, 5 minutos depois que o Windows inicia e a cada 15 minutos. É normal vê-la em execução por alguns minutos antes de um horário agendado, porque ela espera o momento exato.

## Valores para scripts e inventário

`HKLM\SOFTWARE\Jornada365\RestorePointManager\State`. Os horários estão em ISO 8601, com o fuso.

| Valor | Significado |
| --- | --- |
| `Health`, `LastResult`, `LastMessage`, `LastResultTime` | Saúde e último resultado, com o texto e o horário |
| `LastRun` | Última verificação |
| `NextDue` | Próximo ponto. Não existe quando depende da próxima inicialização. |
| `LastCreatedName`, `LastCreatedTime`, `LastCreatedSequence` | Último ponto que ele criou |
| `ConsecutiveFailures`, `LastFailure` | Falhas seguidas e o horário da última. Não existem quando não há falhas. |
| `EngineVersion`, `InstalledVersion`, `InstalledAt` | Versão que executou por último, e versão e horário da instalação |

Os outros valores são internos e podem mudar. Para scripts, `& $rpm status --json` é mais fácil.
