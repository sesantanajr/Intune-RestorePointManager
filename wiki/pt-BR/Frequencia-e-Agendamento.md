[English](Frequency-and-Schedule) · **Português (Brasil)**

# Frequência e agendamento

![Exemplos de frequência](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/schedule-examples-pt.png)

| Frequência | Quando | Exemplo |
| --- | --- | --- |
| A cada N horas | N horas depois do último | 6 horas: cerca de quatro por dia, com o dispositivo ligado |
| Diariamente | Todo dia, no *Horário* | 12:00 |
| Semanalmente | No *Dia da semana*, no *Horário* | Segunda-feira às 08:00 |
| Mensalmente | No *Dia do mês*, no *Horário* | Dia 31: no último dia, em meses mais curtos |
| A cada inicialização | Um depois de cada início do Windows | Toda manhã, em dispositivos que são desligados à noite |

*Criar também a cada inicialização* soma a última regra a qualquer outra frequência. Todos os horários são no horário local do dispositivo.

## O primeiro ponto

É criado assim que o dispositivo tem o aplicativo e a política, seja qual for o agendamento. Assim você vê que a implantação funciona. Dali em diante vale o agendamento: um dispositivo que instala o aplicativo de manhã também cria o ponto das 12:00 daquele dia.

## Um dispositivo que estava desligado

Se o dispositivo estiver desligado ou em suspensão no horário, o ponto é criado quando ele voltar, e uma vez só, não importa quantos ele perdeu. O motor não acorda o dispositivo.

Depois que o Windows inicia, o motor espera 5 minutos, para não deixar a entrada do usuário mais lenta.

## Horário exato

A tarefa agendada executa a cada 15 minutos. Quando um ponto está previsto para antes da próxima execução, o motor espera por esse momento. 12:07 significa 12:07.

Mesmo assim, um ponto pode atrasar quando:

- o dispositivo está em suspensão ou acabou de iniciar;
- há outra instalação em andamento. O motor espera até 10 minutos para o Windows Installer terminar;
- uma das [condições](Referencia-das-Politicas#condições-para-criar-pontos-de-restauração) não foi atendida;
- a última tentativa falhou. O motor espera 15 minutos, depois 30, até chegar a 6 horas. Reiniciar o dispositivo ou mudar a política encerra a espera.

## O que conta como inicialização

Um reinício, um início depois de desligar e também um início com a **Inicialização Rápida**, em que o Windows só recupera o kernel do disco. Voltar da suspensão ou da hibernação não conta.

## Menos de 24 horas entre pontos

O Windows ignora um ponto novo quando o último tem menos de 24 horas. O motor libera esse limite só enquanto cria o próprio ponto e depois devolve o valor original. Por isso *A cada N horas* funciona com qualquer número de horas, e os outros programas não percebem. Veja [o limite de 24 horas](Arquitetura#o-limite-de-24-horas).

## Mudanças no relógio

- Horário de verão: o agendamento segue o relógio do dispositivo. Uma hora que acontece duas vezes não cria dois pontos.
- Atrasar o relógio não interrompe o agendamento.
