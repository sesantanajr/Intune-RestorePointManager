[English](Frequency-and-Schedule) · **Português (Brasil)**

# Frequência e agendamento

![Exemplos de frequência](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/schedule-examples-pt.png)

A tarefa agendada verifica **5 minutos após a inicialização e a cada 15 minutos**. Em cada verificação o motor compara a política com `LastSatisfied`, a última vez em que o agendamento foi cumprido (ponto criado, ou pulado porque já havia um recente). Todos os horários são a **hora local do dispositivo**.

| Frequência | Devido quando | Exemplo |
| --- | --- | --- |
| A cada N horas (1) | Passaram pelo menos N horas (menos 5 minutos de tolerância) desde o último | `IntervalHours = 6` → cerca de 4 por dia com o dispositivo ligado |
| Diariamente (2) | O *Horário* mais recente já passou e nada foi criado desde então | `12:00` → um por dia, na primeira verificação após o meio-dia |
| Semanalmente (3) | O *Dia da semana* + *Horário* mais recente já passou | Segunda `08:00` → um por semana |
| Mensalmente (4) | O *Dia do mês* + *Horário* mais recente já passou | Dia 31 → dia 31, ou o último dia nos meses mais curtos |
| A cada inicialização (5) | O dispositivo iniciou depois do último | Um após cada reinício ou inicialização completa |

*Criar também a cada inicialização* soma a regra de inicialização a qualquer frequência.

## Recuperação

Se o dispositivo estiver desligado ou suspenso no horário, o ponto é criado na **primeira verificação depois que ele volta** (5 minutos após a inicialização ou a próxima verificação de 15 minutos). Só **um** ponto é criado, quantos horários tenham sido perdidos.

## Primeira execução

Logo após a instalação, a primeira verificação cria um ponto (motivo `FirstRun`), para você confirmar a implantação na hora. Em um agendamento diário instalado de manhã, o horário de 12:00 do mesmo dia cria um segundo; daí em diante segue o agendamento.

## Precisão

* Até 15 minutos de atraso (o intervalo de verificação), mais o tempo que o dispositivo leva para acordar.
* O limite de 24 horas do Windows entre pontos é liberado só na chamada do próprio motor, então intervalos menores que 24 horas funcionam. Veja [Arquitetura](Arquitetura#o-limite-de-24-horas-do-windows).
* **Inicialização Rápida**: *Desligar* com a Inicialização Rápida ligada retoma um kernel hibernado e não é uma nova inicialização. *A cada inicialização* conta só reinícios e inicializações completas.
* Atrasar o relógio não trava o agendamento: um `LastSatisfied` no futuro é ignorado.

## Escolhendo a frequência

| Objetivo | Sugestão |
| --- | --- |
| Dispositivos de escritório | Diariamente às 12:00, retenção 10 |
| Dispositivos com muita mudança (TI, desenvolvedores) | A cada 6 horas, retenção 20, pular se recente 60 min |
| Antes do patch mensal | Mensalmente, dia 7, retenção 3 |
| Quiosques e dispositivos compartilhados | A cada inicialização, retenção 5 |

Mais em [Perfis de referência](Perfis-de-Referencia).
