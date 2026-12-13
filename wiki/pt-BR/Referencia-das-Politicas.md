[English](Policy-Reference) · **Português (Brasil)**

# Referência das políticas

As seis políticas são de **computador**, em **Configuração do Computador** > **Jornada 365** > **Pontos de Restauração** (interface em inglês: **Jornada 365** > **Restore Point Manager**). Elas gravam em:

`HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager`

Compatíveis com Windows 10 versão 1809 ou posterior e Windows 11, edições cliente. Valores inválidos (fora do intervalo, formato desconhecido) voltam ao padrão e aparecem como aviso no [log](Conferindo-um-Dispositivo#log).

| # | Política | Obrigatória | Padrão quando não configurada |
| --- | --- | --- | --- |
| 1 | [Ativar pontos de restauração agendados](#1-ativar-pontos-de-restauração-agendados) | **Sim** | Desligado: nada é criado |
| 2 | [Nome do ponto de restauração](#2-nome-do-ponto-de-restauração) | Não | `Intune - {DATE} {TIME}`, `yyyy-MM-dd`, `HH:mm`, alteração de configurações do sistema |
| 3 | [Frequência dos pontos de restauração](#3-frequência-dos-pontos-de-restauração) | Não | Diariamente às 12:00 |
| 4 | [Ativar a Proteção do Sistema na unidade do Windows](#4-ativar-a-proteção-do-sistema-na-unidade-do-windows) | Recomendada | Proteção do Sistema não é alterada |
| 5 | [Quantidade máxima de pontos mantidos](#5-quantidade-máxima-de-pontos-mantidos) | Não | Sem limite (o Windows ainda apaga os mais antigos quando o espaço enche) |
| 6 | [Condições para criar pontos de restauração](#6-condições-para-criar-pontos-de-restauração) | Não | Cria também na bateria; nunca pula |

## 1. Ativar pontos de restauração agendados

A chave geral.

| Estado | Efeito |
| --- | --- |
| Habilitado | Os pontos são criados conforme as demais políticas. |
| Desabilitado / Não configurado | Esta solução não cria nada (`LastResult = NotEnabled`). Pontos criados pelo próprio Windows (atualizações, drivers, instaladores) não são afetados. |

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `Enabled` | REG_DWORD | 1 = ligado, 0 = desligado |

![Ativar pontos de restauração agendados](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/07-setting-enable.png)

## 2. Nome do ponto de restauração

Define a descrição exibida na *Restauração do Sistema* (`rstrui.exe`) e no `Get-ComputerRestorePoint`.

| Campo | Valor no registro | Tipo | Limites | Padrão |
| --- | --- | --- | --- | --- |
| Modelo do nome | `NameTemplate` | REG_SZ | até 200 caracteres | `Intune - {DATE} {TIME}` |
| Formato da data | `DateFormat` | REG_SZ | até 40 caracteres | `yyyy-MM-dd` |
| Formato da hora | `TimeFormat` | REG_SZ | até 40 caracteres | `HH:mm` |
| Tipo | `RestorePointType` | REG_DWORD | 12 ou 0 | 12 |

* **Marcadores**: `{DATE}`/`{DATA}`, `{TIME}`/`{HORA}`, `{COMPUTER}`/`{COMPUTADOR}` (sem diferenciar maiúsculas).
* Se o modelo não tiver marcador de data nem de hora, a data e a hora são **acrescentadas** no fim, para que todo nome seja único.
* **Tipo**: *Alteração de configurações do sistema* (12, `MODIFY_SETTINGS`) é o tipo neutro recomendado. *Instalação de aplicativo* (0, `APPLICATION_INSTALL`) só muda o rótulo que o Windows mostra.
* O nome final é limitado a 200 caracteres; caracteres de controle são removidos e espaços repetidos viram um só.

O padrão do ADML em português é `Intune - {DATA} {HORA}` com `dd/MM/yyyy`. Detalhes e exemplos: [Nome do ponto de restauração](Nome-do-Ponto-de-Restauracao).

![Nome do ponto de restauração](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/08-setting-name.png)

## 3. Frequência dos pontos de restauração

| Campo | Valor no registro | Tipo | Valores | Usado quando |
| --- | --- | --- | --- | --- |
| Frequência | `Frequency` | REG_DWORD | 1 a cada N horas, 2 diária, 3 semanal, 4 mensal, 5 a cada inicialização | sempre |
| Intervalo (horas) | `IntervalHours` | REG_DWORD | 1-720 | a cada N horas |
| Horário | `TimeOfDay` | REG_SZ | `HH:mm`, 24 h, hora local do dispositivo | diária, semanal, mensal |
| Dia da semana | `DayOfWeek` | REG_DWORD | 0 domingo ... 6 sábado | semanal |
| Dia do mês | `DayOfMonth` | REG_DWORD | 1-31 (último dia nos meses mais curtos) | mensal |
| Criar também a cada inicialização | `CreateAtStartup` | REG_DWORD | 0/1 | qualquer frequência |

Como cada frequência se comporta, recuperação e precisão: [Frequência e agendamento](Frequencia-e-Agendamento).

![Opções de frequência](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/09-setting-frequency-options.png)

## 4. Ativar a Proteção do Sistema na unidade do Windows

O Windows só cria pontos quando a Proteção do Sistema está ligada na unidade. Muitos dispositivos novos vêm com ela desligada.

| Estado | Efeito |
| --- | --- |
| Habilitado | Antes de cada ponto o motor executa `Enable-ComputerRestore` na unidade do Windows. Depois que um ponto é criado, se o *Uso máximo do disco* for de 1 a 100, define o limite das cópias de sombra com `vssadmin resize shadowstorage` nessa porcentagem da unidade (uma vez por valor; mudar o valor aplica de novo). 0 mantém o limite atual. |
| Desabilitado / Não configurado | A Proteção do Sistema não é alterada. Se estiver desligada, toda tentativa falha (`LastResult = Failed`, a mensagem cita `SystemProtectionOff`). |

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `EnsureSystemProtection` | REG_DWORD | 1 = ligar |
| `MaxStoragePercent` | REG_DWORD | 0-100 (0 = não alterar) |

> Quando o espaço enche, o **Windows** apaga os pontos mais antigos (de qualquer origem) para abrir espaço. Valores típicos: 5% a 10%.

![Proteção do Sistema](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/11-setting-system-protection.png)

## 5. Quantidade máxima de pontos mantidos

| Estado | Efeito |
| --- | --- |
| Habilitado, 1-64 | Depois de cada ponto novo, os mais antigos **criados por esta solução** além do limite são apagados (evento 1002). Pontos do Windows Update, de instaladores ou de outras ferramentas nunca são apagados e não contam. |
| Habilitado com 0 / Não configurado | Sem limite; só o Windows apaga pontos quando o espaço enche. |

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `MaxRestorePoints` | REG_DWORD | 0-64 |

O motor identifica os próprios pontos pelo número de sequência (`OwnedSequences` na [chave de estado](Conferindo-um-Dispositivo#3-estado)), não pelo nome, então mudar o modelo do nome não deixa pontos antigos órfãos.

![Retenção](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/12-setting-retention.png)

## 6. Condições para criar pontos de restauração

| Campo | Valor no registro | Tipo | Valores | Efeito |
| --- | --- | --- | --- | --- |
| Não criar na bateria | `SkipOnBattery` | REG_DWORD | 0/1 | Em notebook na bateria, um ponto devido espera (`WaitingForACPower`) e é criado na primeira verificação depois que o carregador é ligado. |
| Pular se houve um ponto nos últimos N minutos | `SkipIfRecentMinutes` | REG_DWORD | 0-10080 (7 dias) | Se **qualquer** ponto (por exemplo, um do Windows Update) for mais novo que N minutos, este é pulado (evento 1003) e o agendamento conta como cumprido. 0 = nunca pular. |

![Condições](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/13-setting-conditions.png)

## Combinações prontas

Veja [Perfis de referência](Perfis-de-Referencia) para combinações sugeridas (diário padrão, notebooks, quiosques, antes do patch mensal).
