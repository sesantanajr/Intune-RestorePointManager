[English](Architecture) · **Português (Brasil)**

# Arquitetura

![Arquitetura](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/architecture-pt.png)

## Componentes

| Componente | Onde | Papel |
| --- | --- | --- |
| ADMX/ADML | *Modelos Administrativos importados* do Intune ou Central Store da GPO | Define seis políticas de computador em **Jornada 365** > **Pontos de Restauração** |
| Chave da política | `HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager` | A **única** fonte de configuração. Gravada pelo Intune (Policy CSP) ou pela GPO |
| Motor | `%ProgramData%\Jornada365\RestorePointManager\RestorePointManager.ps1` | Lê a política, decide, cria o ponto, aplica a retenção |
| Tarefa agendada | `\Jornada365\RestorePointManager` | Executa o motor como `SYSTEM`, 5 minutos após a inicialização e a cada 15 minutos |
| Chave de estado | `HKLM\SOFTWARE\Jornada365\RestorePointManager\State` | Última execução, último resultado, último ponto, pontos próprios |
| Log | `%ProgramData%\Jornada365\RestorePointManager\Logs\RestorePointManager.log` | Rotacionado em 1 MB (uma cópia `.1`) |
| Eventos | Log Aplicativo, origem `RestorePointManager` | 1000 criado, 1001 falhou, 1002 removido pela retenção, 1003 pulado |

## Por que uma tarefa agendada?

O Windows não tem um valor de registro que crie pontos de restauração agendados com nome personalizado: o registro só guarda configurações. Algo precisa ler a política e chamar a API da Restauração do Sistema. O jeito mais nativo é uma tarefa agendada do próprio Windows executando o Windows PowerShell 5.1 nativo. A tarefa não tem configuração própria: mude a política no Intune e a próxima verificação (no máximo 15 minutos depois que a política chega ao dispositivo) já segue a mudança.

## O que o motor decide a cada 15 minutos

![Fluxo de decisão](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/decision-flow-pt.png)

1. **Política habilitada?** Se não, `NotEnabled` e nada mais acontece.
2. **Restauração desligada por política do Windows** (`DisableSR`)? Então `DisabledByWindowsPolicy`.
3. **Está devido?** Veja [Frequência e agendamento](Frequencia-e-Agendamento). Se não, `NotDue`.
4. **Na bateria** com *Não criar na bateria*? Então `WaitingForACPower`; tenta de novo 15 minutos depois.
5. **Outro ponto** (de qualquer origem) nos últimos N minutos? Então `SkippedRecentRestorePoint` e o agendamento conta como cumprido.
6. Liga a **Proteção do Sistema** e define o limite de disco, quando a política pede.
7. **Cria** o ponto com `SystemRestore.CreateRestorePoint` (WMI `root/default`), tipo de evento 100 (início de alteração do sistema), com o tipo definido na política (12 ou 0).
8. **Confere** se existe um ponto novo com exatamente aquela descrição. Se não, `Failed` (evento 1001).
9. Registra o ponto como próprio, aplica a **retenção** (evento 1002 a cada remoção) e grava `Created` (evento 1000).

## O limite de 24 horas do Windows

Por padrão o Windows ignora em silêncio um novo ponto quando outro tem menos de 24 horas (`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore\SystemRestorePointCreationFrequency`, 1440 minutos quando ausente). Isso quebraria qualquer agendamento menor que um dia. O motor define o valor como `0` só durante a própria chamada e restaura o valor original (ou o apaga, se não existia) logo depois, então o Windows Update e os instaladores mantêm o comportamento padrão.

## Concorrência

O motor usa um mutex global (`Global\Jornada365.RestorePointManager`). A tarefa está configurada para *Não iniciar uma nova instância*, com limite de execução de uma hora. Duas execuções nunca criam dois pontos ao mesmo tempo.
