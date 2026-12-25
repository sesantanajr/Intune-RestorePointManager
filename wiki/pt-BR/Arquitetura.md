[English](Architecture) · **Português (Brasil)**

# Arquitetura

![O perfil do Intune grava a política no registro, o aplicativo Win32 instala uma tarefa agendada, a tarefa executa o motor e o motor chama a Restauração do Sistema](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/architecture-pt.png)

## As partes

| Parte | Onde | O que faz |
| --- | --- | --- |
| ADMX e ADML | Intune, ou Repositório Central da Política de Grupo | Descrevem as políticas para o console |
| Política | `HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager` | A única configuração do motor. Quem a grava é o Intune ou a Política de Grupo. |
| Motor | `C:\Program Files\Jornada365\RestorePointManager\RestorePointManager.exe` | Lê a política, decide, cria o ponto, apaga os antigos dele e termina |
| Tarefa agendada | `\Jornada365\Restore Point Manager` | Executa o motor como SYSTEM, 5 minutos depois que o Windows inicia e a cada 15 minutos |
| Estado | `HKLM\SOFTWARE\Jornada365\RestorePointManager\State` | O que o motor precisa lembrar e o que os [relatórios leem](Conferindo-um-Dispositivo#valores-para-scripts-e-inventário) |
| Log | `%SystemRoot%\Logs\RestorePointManager` | O que aconteceu, até 2 MB |
| Eventos | Log Aplicativo, origem `RestorePointManager` | [Eventos 1000 a 1007](Conferindo-um-Dispositivo#eventos) |

## Por que uma tarefa agendada, e não um serviço

O Windows tem políticas para desligar a Restauração do Sistema, mas nenhuma que crie pontos de forma agendada e com um nome escolhido por você. Alguma coisa precisa executar no dispositivo.

Um serviço ficaria na memória o dia inteiro para trabalhar por alguns segundos. A tarefa leva milissegundos em cada verificação, e o Windows já cuida de iniciá-la, limitar o tempo dela e nunca executar duas ao mesmo tempo. A tarefa não tem configurações próprias: quando a política muda, a próxima verificação já a segue.

## O que cada verificação decide

![Fluxo de decisão do motor](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/decision-flow-pt.png)

1. **Arrumar.** Se a última execução foi interrompida enquanto criava um ponto, ele devolve a configuração do Windows. Se a versão 1.0 estiver no dispositivo, ele a remove.
2. **Está ligado?** Sem a política ele termina aqui, e também no Windows Server ou quando uma política do Windows desliga a Restauração do Sistema.
3. **Está na hora de um ponto?** Primeiro os pontos sob demanda, depois o [agendamento](Frequencia-e-Agendamento). Se houver um previsto para os próximos minutos, o motor espera por ele.
4. **É um bom momento?** Ele espera 5 minutos depois que o Windows inicia, o Windows Installer, a tomada e o espaço livre, e espera mais a cada falha.
5. **Há um recente?** Se a política pedir, um ponto recente de qualquer origem conta.
6. **Criar.** Ele liga a Proteção do Sistema e define o limite de disco, quando a política pede, e chama a API da Restauração do Sistema do Windows (`SRSetRestorePointW`).
7. **Conferir.** O Windows pode responder *sucesso* sem criar nada, e só mostra um ponto novo um ou dois segundos depois. O motor o procura por até um minuto, e só então informa `Created`, ou uma falha.
8. **Apagar os antigos**, mas só os dele.

## Quais pontos são dele

Depois de cada criação, o motor anota o número de sequência, o horário e o nome do ponto. Ele só apaga um ponto quando os três são iguais. O número de sequência sozinho não basta, porque o Windows pode recomeçar a contagem.

Ele anota o nome antes de começar. Se o dispositivo for desligado no meio, ou se o Windows demorar para mostrar o ponto, a próxima verificação o encontra em vez de criar outro. O mesmo vale depois que alguém volta para um ponto, o que também faz o registro voltar no tempo: o motor reconhece pelo nome aquele ponto e os mais novos, que o Windows mantém.

Quando substitui a versão 1.0, ele também assume os pontos dela. São os que estão na lista dela e os que têm exatamente o nome que a política dá para o momento em que foram criados.

## O limite de 24 horas

O Windows ignora um ponto novo quando o último tem menos de 24 horas, e mesmo assim responde que deu tudo certo. O limite é o valor `SystemRestorePointCreationFrequency`, em `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore`.

O motor guarda o valor original, muda para 0, cria o ponto e devolve o original. Se o dispositivo for desligado no meio, a próxima execução corrige. Assim o Windows Update e os instaladores de outros programas continuam com o limite que sempre tiveram.

## Um de cada vez

Só uma instância trabalha por vez. As outras encontram um arquivo bloqueado na pasta do log, que só administradores podem abrir. O motor não segura o bloqueio enquanto espera um horário agendado, então o `create` sempre funciona.
