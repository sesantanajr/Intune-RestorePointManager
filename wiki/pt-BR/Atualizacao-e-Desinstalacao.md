[English](Upgrade-and-Uninstall) · **Português (Brasil)**

# Atualização e desinstalação

## Atualização

1. Baixe a nova release.
2. **Script de plataforma**: abra o script existente no Intune > **Properties** > **Script settings** > envie o novo `Install-RestorePointManager.ps1`. O Intune executa o script de novo quando o conteúdo muda.
   **Correções (*Remediations*)**: troque os scripts de detecção e de correção. A detecção informa `Outdated` nos dispositivos com o motor antigo e a correção os atualiza.
3. Se as notas da release disserem que o ADMX mudou, atualize a importação também ([Importação do ADMX no Intune](Importacao-do-ADMX-no-Intune#atualizando-para-uma-nova-versão-do-admx)).

Estado, pontos próprios e log são mantidos entre versões.

## Desinstalação

1. Remova a **atribuição** do perfil (ou apague-o). O Intune remove os valores da política dos dispositivos.
2. Remova a atribuição do script de plataforma ou da correção de instalação.
3. Implante `scripts/Uninstall-RestorePointManager.ps1` como script de plataforma (SYSTEM, 64 bits) nos mesmos dispositivos.

O desinstalador remove a tarefa agendada, a pasta `%ProgramData%\Jornada365\RestorePointManager`, a chave `HKLM\SOFTWARE\Jornada365\RestorePointManager` e a origem de eventos. Ele **mantém**:

* os pontos já criados: pertencem à Restauração do Sistema do Windows. Apague-os em *Propriedades do Sistema* > *Proteção do Sistema* > *Configurar* > *Excluir*, se quiser;
* a Proteção do Sistema e o limite de disco, como estão;
* a chave da política, que pertence ao Intune ou à GPO.

Código de saída 0 = removido (ou não presente), 1 = falha.
