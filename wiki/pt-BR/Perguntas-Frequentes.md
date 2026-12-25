[English](FAQ) · **Português (Brasil)**

# Perguntas frequentes

## Antes de implantar

**Um ponto de restauração é um backup?**
Não. Ele tem arquivos do sistema, drivers, programas e o registro, e fica no mesmo disco. Ele não tem os documentos do usuário. Para eles, use o OneDrive ou um backup.

**O Windows não cria pontos de restauração sozinho?**
Às vezes, antes de algumas atualizações e instalações, se a Proteção do Sistema estiver ligada. Em muitos dispositivos novos ela está desligada. Não há política do Windows para criar pontos de forma agendada.

**É a mesma coisa que o *Point-in-time restore* do Windows 11?**
Não. O [Point-in-time restore](https://learn.microsoft.com/windows/configuration/point-in-time-restore) é um recurso mais novo do Windows 11. Ele leva o dispositivo inteiro, inclusive os arquivos do usuário, de volta a um momento das últimas 72 horas, no máximo. A Restauração do Sistema existe em todas as versões do Windows com suporte, pode manter pontos por semanas e não altera os documentos do usuário. Os dois usam o mesmo espaço em disco: antes de usá-los juntos, leia os [limites](Limitacoes-Conhecidas#limites-da-restauração-do-sistema).

**Quanto espaço em disco ele usa?**
No máximo o que você definir em *Uso máximo do disco*. Os pontos só guardam mudanças, então o uso depende de quanto muda no dispositivo. Quando o espaço enche, o Windows apaga os mais antigos.

**Ele deixa o dispositivo lento?**
Uma verificação leva alguns milissegundos. Criar um ponto leva de alguns segundos a um minuto, com alguma atividade de disco. A tarefa executa com prioridade baixa.

**Precisa de Internet?**
Não, só para instalar.

**Funciona sem o Intune?**
Sim, com a [Política de Grupo](Implantacao-por-GPO) ou com qualquer ferramenta que instale um MSI e grave valores no registro.

**Funciona no Windows Home?**
O Windows Home tem a Restauração do Sistema, mas não pode ser gerenciado pelo Intune nem pela Política de Grupo. O projeto não o testa.

**Funciona no Windows Server?**
Não. O Windows Server não tem Restauração do Sistema, e o instalador avisa.

**Por que o programa não é assinado?**
Um certificado de assinatura de código tem custo anual, e este é um projeto gratuito. Veja [o que isso significa para os seus dispositivos](Modelo-de-Seguranca#o-programa-não-é-assinado).

## Pontos de restauração

**Como o usuário volta para um ponto?**
Com direitos de administrador: pesquise *Criar um ponto de restauração* > **Restauração do Sistema**, ou execute `rstrui.exe`. Se o Windows não iniciar: **Solução de Problemas** > **Opções avançadas** > **Restauração do Sistema**, no ambiente de recuperação. Ele pede a chave de recuperação do BitLocker, que está no Microsoft Entra ID ou no Active Directory.

**O que acontece com o aplicativo quando alguém volta para um ponto?**
Ele continua funcionando. O registro também volta no tempo, então o motor deixa de conhecer os próprios pontos mais novos. Ele os encontra de novo [pelo nome](Arquitetura#quais-pontos-são-dele), e não apaga nada durante cerca de 10 horas de uso, para que o Intune possa enviar antes as políticas atuais. Se o ponto for mais antigo que o aplicativo ou a política, o Intune os envia de novo.

**Ele apaga os pontos do Windows Update ou de outros programas?**
Não. Ele só apaga os que ele mesmo criou. Mas o Windows apaga os mais antigos, de qualquer origem, quando o espaço enche.

**Posso ter um por hora?**
Pode: *A cada N horas*, com 1. Defina uma quantidade máxima e acompanhe o uso do disco nos dispositivos piloto.

**O que acontece se o dispositivo estiver desligado no horário?**
O ponto é criado quando ele voltar, uma vez só.

**O usuário consegue desligar isso?**
Não, sem direitos de administrador.

**Posso criar um agora em todos os dispositivos?**
Pode: [Criar um ponto de restauração agora](Referencia-das-Politicas#criar-um-ponto-de-restauração-agora-sob-demanda).

**Os pontos sumiram. Por quê?**
Normalmente o espaço encheu. A maioria das atualizações de recursos do Windows também os apaga. Veja a [solução de problemas](Solucao-de-Problemas#algo-parece-errado).

## O console

**As configurações podem ficar em português no Intune?**
Podem. Importe o [ADML em português](Importacao-do-ADMX-no-Intune#qual-adml-escolher).

**Existe um relatório de todos os dispositivos?**
Sim, com as [Remediations](Opcoes-de-Instalacao-do-Motor#remediations-relatório-e-reparo), se você tiver a licença. Sem ela, o relatório do aplicativo diz onde ele está instalado, e os [eventos](Conferindo-um-Dispositivo#eventos) podem ir para a sua ferramenta de monitoramento.
