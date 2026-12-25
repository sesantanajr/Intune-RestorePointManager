[English](Known-Limitations) · **Português (Brasil)**

# Limitações conhecidas

## O que foi testado, e onde

A cada mudança, o [GitHub Actions](https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml) instala os pacotes reais em dois sistemas reais, usa e quebra coisas de propósito. Um release só sai quando tudo passa.

| O quê | Windows 11 Enterprise 25H2, ARM64 | Windows Server 2025, x64 |
| --- | --- | --- |
| Instalar, reparar, atualizar e desinstalar | Sim | Sim |
| Uma atualização que falha no meio devolve a versão antiga | Sim | Sim |
| Substituir a versão 1.0 | Sim, com o agendamento e os pontos dela | Sim |
| Permissões e links plantados no `ProgramData` | Sim | Sim |
| Criar e listar pontos de restauração | Sim, com o programa ARM64 e com o programa x64 | O Windows Server não tem |
| Horário exato, sob demanda, limite de 24 horas, criação interrompida, espera por espaço livre | Sim | |
| Depois que alguém volta para um ponto | Sim: com o registro tirado de dentro de um ponto real, e com uma Restauração do Sistema real até o reinício que ela pede | |
| Ligar a Proteção do Sistema, limite de uso do disco, quantidade máxima | Sim | |

O agendamento, os nomes, os limites, as novas tentativas e a leitura das políticas também têm testes de unidade, que não dependem do Windows. Um deles simula dois anos de um notebook que falha, é desligado no meio de uma criação e às vezes volta para um ponto.

**O que os testes não cobrem:** o Windows 11 em um processador x64 (o GitHub não tem um dispositivo assim, então o programa x64 cria os pontos dele no dispositivo ARM64), o Windows 10, a Inicialização Rápida (só a detecção foi conferida à mão, em um Windows 11 x64), uma restauração completa do sistema com o reinício, o upload para um tenant real do Intune e a Política de Grupo. Comece sempre com um grupo piloto.

Se o centro de administração do Intune não aceitar o arquivo `.intunewin`, gere o seu a partir do MSI com a [Microsoft Win32 Content Prep Tool](https://github.com/microsoft/Microsoft-Win32-Content-Prep-Tool) e, por favor, [abra uma issue](https://github.com/sesantanajr/Intune-RestorePointManager/issues). O portal também pode avisar que o pacote foi feito com uma versão antiga da ferramenta. Isso não tem efeito.

## Limites da Restauração do Sistema

- **Não é um backup.** Os pontos têm arquivos do sistema, drivers, programas e o registro, no mesmo disco. Eles não têm os documentos do usuário.
- **O Windows apaga pontos por conta própria**: os mais antigos quando o espaço enche e, normalmente, todos em uma atualização de recursos.
- **Pontos antigos podem ser recusados.** O Windows 11 versão 24H2 e posteriores só voltam para pontos que [passam em verificações de segurança](https://learn.microsoft.com/windows/win32/sr/restoring-the-system). Um ponto com mais de 60 dias pode não passar.
- **Só a unidade do Windows.** As outras unidades não são incluídas.
- **O Windows Server não tem Restauração do Sistema**, e o Windows de 32 bits não é aceito.
- **O Point-in-time restore usa o mesmo espaço.** Esse recurso mais novo do Windows 11 tem o próprio [limite de uso do disco](https://learn.microsoft.com/windows/configuration/point-in-time-restore), que é o mesmo limite que esta solução define. Se você usa os dois, defina *Uso máximo do disco* como 0 aqui e configure o limite só lá.

## Limites desta solução

- **O dispositivo não é acordado.** Um ponto previsto para quando o dispositivo estava em suspensão ou desligado é criado quando ele volta.
- **Os horários são locais.** 12:00 é o meio-dia de cada dispositivo.
- **Alguns pontos podem ficar para trás.** Depois que o dispositivo é desligado durante uma criação, ou que alguém volta para um ponto, o motor encontra de novo os próprios pontos [pelo nome](Arquitetura#quais-pontos-são-dele). Os que ele não reconhece ficam até o Windows apagá-los.
- **Uma volta pelo ambiente de recuperação pode passar despercebida.** Nas horas depois que alguém volta para um ponto, o motor não apaga nada, porque [a política também volta no tempo](Arquitetura#quais-pontos-são-dele). Pelo ambiente de recuperação, o Windows pode não deixar nenhum sinal de que voltou. Nesse caso, limites antigos e menores podem apagar pontos antes que o Intune envie os atuais.
- **Não resiste a administradores.** Quem administra o dispositivo pode parar o motor ou apagar pontos.
- **Não é assinado.** Veja [o que isso significa](Modelo-de-Seguranca#o-programa-não-é-assinado).
- **Um idioma por tenant.** O Intune guarda um ADML para cada ADMX. O programa, o log e os eventos são em inglês.
- **O nome usa os meses em inglês**, em qualquer idioma do Windows. Veja os [formatos de data e hora](Nome-do-Ponto-de-Restauracao#formatos-de-data-e-hora).
