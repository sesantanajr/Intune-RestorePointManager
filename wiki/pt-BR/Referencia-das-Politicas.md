[English](Policy-Reference) · **Português (Brasil)**

# Referência das políticas

As políticas ficam em **Configuração do Computador** > **Jornada 365** > **Pontos de Restauração**. Elas gravam valores no registro, em:

`HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager`

| Política | Desde | Quando não configurada |
| --- | --- | --- |
| [Ativar pontos de restauração agendados](#ativar-pontos-de-restauração-agendados) | 1.0 | Desligada: nada é criado |
| [Nome do ponto de restauração](#nome-do-ponto-de-restauração) | 1.0 | `Intune - {DATE} {TIME}`, com `yyyy-MM-dd` e `HH:mm` |
| [Frequência dos pontos de restauração](#frequência-dos-pontos-de-restauração) | 1.0 | Todo dia às 12:00 |
| [Distribuir os pontos de restauração em um período](#distribuir-os-pontos-de-restauração-em-um-período) | **2.0** | Sem atraso |
| [Criar um ponto de restauração agora (sob demanda)](#criar-um-ponto-de-restauração-agora-sob-demanda) | **2.0** | Nenhum |
| [Ativar a Proteção do Sistema na unidade do Windows](#ativar-a-proteção-do-sistema-na-unidade-do-windows) | 1.0 | A Proteção do Sistema não é alterada |
| [Espaço livre mínimo na unidade do Windows](#espaço-livre-mínimo-na-unidade-do-windows) | **2.0** | Sem mínimo |
| [Quantidade máxima de pontos mantidos](#quantidade-máxima-de-pontos-mantidos) | 1.0 | Sem limite |
| [Idade máxima dos pontos mantidos](#idade-máxima-dos-pontos-mantidos) | **2.0** | Sem limite |
| [Condições para criar pontos de restauração](#condições-para-criar-pontos-de-restauração) | 1.0 | Sem condições |
| [Gravar um log detalhado](#gravar-um-log-detalhado) | **2.0** | Log normal |

Bom saber:

- As políticas marcadas com 2.0 precisam da versão 2.0 do aplicativo. A versão 1.0 as ignora.
- Um valor inválido é trocado pelo padrão, e o [`status`](Linha-de-Comando#status) e o log avisam.
- Uma mudança vale a partir da próxima verificação, até 15 minutos depois que a política chegar.

## Ativar pontos de restauração agendados

A chave geral.

| Estado | Efeito |
| --- | --- |
| Habilitada | O dispositivo cria pontos de restauração conforme as outras políticas |
| Desabilitada ou não configurada | O Restore Point Manager não cria nem altera nada. O Windows continua criando os pontos dele. |

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `Enabled` | REG_DWORD | 1 = ligado, 0 = desligado |

## Nome do ponto de restauração

O nome que a *Restauração do Sistema* (`rstrui.exe`) mostra. A página [nome do ponto de restauração](Nome-do-Ponto-de-Restauracao) tem os formatos e exemplos.

| Campo | Valor no registro | Tipo | Valores | Padrão |
| --- | --- | --- | --- | --- |
| Modelo do nome | `NameTemplate` | REG_SZ | Texto com `{DATA}`, `{HORA}`, `{COMPUTADOR}` e `{BUILD}` | `Intune - {DATE} {TIME}` |
| Formato da data | `DateFormat` | REG_SZ | Formato de data do .NET | `yyyy-MM-dd` |
| Formato da hora | `TimeFormat` | REG_SZ | Formato de hora do .NET | `HH:mm` |
| Tipo | `RestorePointType` | REG_DWORD | 12 = alteração de configurações do sistema, 0 = instalação de aplicativo | 12 |

O padrão vale quando a política não está configurada. Ao habilitar a política em um console em português, os campos já vêm com `Intune - {DATA} {HORA}` e `dd/MM/yyyy`.

O tipo é um rótulo que o Windows registra. Mantenha *Alteração de configurações do sistema*, a menos que alguma ferramenta sua espere o outro.

## Frequência dos pontos de restauração

A página [frequência e agendamento](Frequencia-e-Agendamento) explica cada opção, com exemplos.

| Campo | Valor no registro | Tipo | Valores | Usado por |
| --- | --- | --- | --- | --- |
| Frequência | `Frequency` | REG_DWORD | 1 = a cada N horas, 2 = diária, 3 = semanal, 4 = mensal, 5 = a cada inicialização | |
| Intervalo (horas) | `IntervalHours` | REG_DWORD | 1 a 720 | A cada N horas |
| Horário | `TimeOfDay` | REG_SZ | `HH:mm`, no horário local do dispositivo | Diária, semanal, mensal |
| Dia da semana | `DayOfWeek` | REG_DWORD | 0 = domingo a 6 = sábado | Semanal |
| Dia do mês | `DayOfMonth` | REG_DWORD | 1 a 31; em meses mais curtos, o último dia | Mensal |
| Criar também a cada inicialização | `CreateAtStartup` | REG_DWORD | 1 = sim, 0 = não | Todas |

## Distribuir os pontos de restauração em um período

Sem esta política, todos os dispositivos criam pontos no mesmo minuto. Isso pode ser demais para máquinas virtuais que usam o mesmo armazenamento. Com ela, cada dispositivo sorteia uma quantidade de minutos entre 0 e o máximo e fica sempre com ela: com 12:00 e máximo de 120, um dispositivo que sorteou 37 cria os pontos às 12:37 todos os dias.

Vale para as frequências diária, semanal e mensal. Não vale para *A cada N horas*, para inicializações, para o primeiro ponto do dispositivo nem para pontos sob demanda.

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `RandomDelayMinutes` | REG_DWORD | 0 a 720 |

## Criar um ponto de restauração agora (sob demanda)

Cria mais um ponto, fora do agendamento, em cada dispositivo que receber a política. Use antes de uma mudança grande, como uma atualização de recursos ou um driver novo.

1. Digite um identificador, por exemplo `CHG-1042`, e salve o perfil.
2. Cada dispositivo cria o ponto na próxima verificação, até 15 minutos depois que a política chegar, e acrescenta o identificador ao nome: `Intune - 24/12/2026 15:10 [CHG-1042]`.
3. O dispositivo guarda o identificador, então faz isso uma vez só. Para outro ponto, digite outro identificador.
4. Quando a mudança terminar, deixe a política como *Não configurado*. Senão, cada dispositivo novo também cria esse ponto.

Ele ignora a condição de bateria e os pontos recentes, mas espera o espaço livre mínimo. *Ativar pontos de restauração agendados* precisa estar habilitada.

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `OnDemandId` | REG_SZ | Até 64 caracteres |

## Ativar a Proteção do Sistema na unidade do Windows

O Windows só cria pontos de restauração com a Proteção do Sistema ligada na unidade do Windows. Em muitos dispositivos novos ela vem desligada.

| Estado | Efeito |
| --- | --- |
| Habilitada | Antes de criar um ponto, o motor liga a Proteção do Sistema se ela estiver desligada (evento 1004). Também limita o espaço dos pontos ao *Uso máximo do disco*, e corrige o limite quando algo o altera. 0 mantém o limite do Windows. |
| Desabilitada ou não configurada | A Proteção do Sistema não é alterada. Se estiver desligada, o resultado é `Failed` e a mensagem diz por quê. |

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `EnsureSystemProtection` | REG_DWORD | 1 = ligar, 0 = não alterar |
| `MaxStoragePercent` | REG_DWORD | 0 a 100, em % da unidade |

Quando o espaço enche, o **Windows** apaga os pontos mais antigos, seja quem for que os criou. De 5 a 10% basta para a maioria dos dispositivos.

A política do Windows *Desativar a Restauração do Sistema* sempre prevalece: enquanto ela estiver habilitada, o motor não cria nada e o resultado é `DisabledByWindowsPolicy`.

## Espaço livre mínimo na unidade do Windows

Os pontos só são criados enquanto a unidade tiver pelo menos este espaço livre. Com menos, o ponto espera (`WaitingForDiskSpace`) e é criado quando houver espaço de novo. Útil para dispositivos com discos pequenos.

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `MinFreeSpaceGB` | REG_DWORD | 0 a 500, 0 = sem mínimo |

## Quantidade máxima de pontos mantidos

Mantém os pontos mais novos **criados pelo Restore Point Manager** e apaga os mais antigos dele (evento 1002). Os pontos do Windows e de outros programas não contam e nunca são apagados.

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `MaxRestorePoints` | REG_DWORD | 0 a 64, 0 = sem limite |

## Idade máxima dos pontos mantidos

Apaga os pontos **criados pelo Restore Point Manager** que forem mais antigos do que isso. O mais novo é sempre mantido, para que um dispositivo que ficou muito tempo desligado não perca o único ponto que tem.

Com os dois limites, um ponto que passar de qualquer um deles é apagado. Mais de 60 dias raramente é útil: o Windows 11 versão 24H2 e posteriores [podem se recusar a voltar para pontos mais antigos](https://learn.microsoft.com/windows/win32/sr/restoring-the-system).

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `MaxAgeDays` | REG_DWORD | 0 a 365, 0 = sem limite |

## Condições para criar pontos de restauração

| Campo | Valor no registro | Tipo | Valores | Efeito |
| --- | --- | --- | --- | --- |
| Não criar na bateria | `SkipOnBattery` | REG_DWORD | 1 = sim, 0 = não | Um ponto que está na hora espera o dispositivo ser ligado na tomada (`WaitingForACPower`) |
| Pular se houve um ponto nos últimos N minutos | `SkipIfRecentMinutes` | REG_DWORD | 0 a 10080, 0 = nunca pular | Se houver um ponto mais novo, do Windows Update por exemplo, este é pulado (`SkippedRecentRestorePoint`) até o próximo horário agendado |

## Gravar um log detalhado

Grava também o que cada verificação decidiu e por quê. Ligue só enquanto investiga um problema. O [log](Conferindo-um-Dispositivo#log) nunca usa mais de 2 MB.

| Valor no registro | Tipo | Valores |
| --- | --- | --- |
| `VerboseLog` | REG_DWORD | 1 = detalhado, 0 = normal |
