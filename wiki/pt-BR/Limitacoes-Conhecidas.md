[English](Known-Limitations) · **Português (Brasil)**

# Limitações conhecidas

* **Só Windows 10/11 cliente.** A Restauração do Sistema não existe no Windows Server; o CI valida instalação e lógica no Windows Server 2025, mas a criação do ponto em si precisa de um dispositivo cliente. Teste em um piloto antes.
* **Até 15 minutos de atraso** em relação ao horário agendado (intervalo de verificação).
* **Inicialização Rápida**: *Desligar* não é uma nova inicialização; *a cada inicialização* conta reinícios e inicializações completas.
* **Hora local**: o agendamento segue o fuso horário do dispositivo.
* **Gestão de espaço do Windows**: quando o espaço reservado enche, o Windows apaga os pontos mais antigos de qualquer origem, antes da retenção.
* **Um ADML no Intune**: o portal mostra inglês ou português, nunca os dois.
* **Não é backup**: pontos cobrem arquivos de sistema, drivers, programas e registro, não os documentos do usuário, e ficam no mesmo disco.
* Política de execução **AllSigned** por GPO bloqueia scripts não assinados mesmo com `-ExecutionPolicy Bypass`.
* **Não é à prova** de administradores locais.
