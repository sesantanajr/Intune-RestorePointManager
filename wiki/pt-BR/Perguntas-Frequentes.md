[English](FAQ) · **Português (Brasil)**

# Perguntas frequentes

**Algum software é instalado?**
Nenhum executável, serviço ou driver. Um script PowerShell em `%ProgramData%` e uma tarefa agendada, ambos recursos nativos do Windows.

**Por que não só valores de registro?**
O registro guarda configurações; não cria nada sozinho em um horário. O Windows não tem política nativa que crie pontos periódicos com nome personalizado. A tarefa lê a política e chama a API da Restauração do Sistema, então tudo o que você configura continua no ADMX.

**Ele apaga os pontos que o Windows Update cria?**
Não. A retenção só mexe nos pontos que a solução criou e registrou.

**Posso ter um ponto por hora?**
Sim (*A cada N horas* = 1). O limite de 24 horas do Windows é liberado só na chamada do motor. Cuide do espaço em disco e defina uma retenção.

**E o dispositivo que está desligado no horário?**
Cria o ponto na primeira verificação depois que ele volta, uma única vez.

**Funciona no Windows 10/11 Home?**
Dispositivos Home raramente são registrados no Intune, mas o motor funciona onde a Restauração do Sistema funciona.

**Quanto disco usa?**
O que o *Uso máximo do disco* permitir (por exemplo, 10 % da unidade do Windows). Pontos guardam só as mudanças, então o uso real costuma ser bem menor.

**Os usuários veem ou alteram?**
Os usuários veem os pontos na *Restauração do Sistema*. Não alteram a política nem o motor sem direitos de administrador.

**Deixa o dispositivo lento?**
Uma verificação leva um segundo. Criar um ponto leva de alguns segundos a um minuto de atividade de disco, no máximo na frequência escolhida.

**Dá para usar sem Intune?**
Sim, com GPO: veja [Implantação por GPO](Implantacao-por-GPO).

**Dá para ter o portal em português?**
Sim: envie `policies/intune-pt-BR/RestorePointManager.adml` no campo do ADML. Veja [Importação do ADMX no Intune](Importacao-do-ADMX-no-Intune#qual-adml-enviar).
