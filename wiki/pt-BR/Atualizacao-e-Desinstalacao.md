[English](Upgrade-and-Uninstall) · **Português (Brasil)**

# Atualização e desinstalação

## A partir da versão 1.0

A versão 2.0 troca os scripts da versão 1.0 por um aplicativo. Seus perfis ficam como estão: os nomes e os valores das políticas são os mesmos.

1. **Remova a atribuição do script da 1.0** (*platform script* ou *Remediation*) no Intune. Se ela ficar, instala a versão 1.0 de novo, e a versão 2.0 a remove de novo todas as vezes (evento 1007).
2. **Adicione o aplicativo**, como na [parte 3 do passo a passo](Implantacao-no-Intune-Passo-a-Passo#parte-3-adicionar-o-aplicativo), primeiro para um grupo piloto.

Em cada dispositivo, o instalador remove a tarefa, os arquivos e os valores da versão 1.0. Os pontos que a versão 1.0 criou ficam no dispositivo. A versão 2.0 os reconhece [pelo nome](Arquitetura#quais-pontos-são-dele), então só mude a política *Nome do ponto de restauração* alguns dias depois da atualização. A quantidade e a idade máximas valem para eles depois de cerca de 10 horas de uso, e um limite de disco menor também.

A versão 1.0 pode deixar desligado o [limite de 24 horas](Arquitetura#o-limite-de-24-horas) do Windows. A primeira execução da versão 2.0 o liga de novo, mesmo em dispositivos sem a política. Se você o desligou de propósito, com `SystemRestorePointCreationFrequency` = 0, faça isso de novo depois da atualização.

Não execute o script de desinstalação da versão 1.0 depois da atualização. Ele apaga valores do registro e a origem de eventos, que a versão 2.0 também usa. Se isso acontecer, instale o aplicativo de novo para reparar.

Dois motivos para não esperar:

- A versão 1.0 tem um [problema de segurança](Modelo-de-Seguranca#versão-10).
- Em versões recentes do Windows, a versão 1.0 pode não perceber que criou um ponto. Aí ela informa uma falha e cria outro a cada 15 minutos.

O [histórico de versões](https://github.com/sesantanajr/Intune-RestorePointManager/blob/main/CHANGELOG.md) (em inglês) tem todo o resto.

### As políticas novas

A versão 2.0 tem mais cinco políticas. O Intune não atualiza um ADMX que já foi importado, então há dois caminhos para tê-las:

| | Adicionar o arquivo extra | Importar de novo |
| --- | --- | --- |
| Melhor para | **Tenants com perfis em uso** | Tenants com um ou dois perfis |
| O que fazer | Importe `policies\extras\RestorePointManagerExtras.admx` e o ADML dele, ao lado do que você já tem. As políticas novas ficam na categoria *Pontos de Restauração (2.0)*. Crie um segundo perfil para elas. | Anote as configurações, apague os perfis, apague o ADMX importado, importe o novo e crie os perfis de novo |
| Efeito nos dispositivos | Nenhum | Enquanto não houver perfil, os dispositivos não criam pontos |
| Resultado | Dois perfis | Um perfil com todas as políticas |

Use só um deles: não importe o arquivo extra junto com o ADMX completo da versão 2.0.

Você não precisa das políticas novas para atualizar. Sem elas, tudo funciona como na 1.0.

Com a **Política de Grupo** não há o que escolher: [troque os arquivos do Repositório Central](Implantacao-por-GPO) pelos novos.

## Para uma versão mais nova

Veja antes as [notas da versão](https://github.com/sesantanajr/Intune-RestorePointManager/releases). Depois, conforme você instalou:

**Aplicativo Win32, um aplicativo novo que substitui o antigo** (recomendado, porque permite avançar em etapas)

1. Adicione a versão nova como um [aplicativo novo](Implantacao-no-Intune-Passo-a-Passo#parte-3-adicionar-o-aplicativo), com a versão dela na regra de detecção.
2. Em **Supersedence**, adicione o aplicativo anterior e deixe *Uninstall previous version* em **No**: o instalador atualiza sozinho.
3. Atribua o aplicativo novo a um grupo piloto e depois aos outros.

**Aplicativo Win32, o mesmo aplicativo**

1. Nas propriedades do aplicativo, troque o arquivo do pacote.
2. Mude a versão na regra de detecção. Sem isso, o Intune considera os dispositivos em dia.

**Remediation ou script de plataforma**: troque os scripts pelos da versão nova.

**MSI**: instale o novo por cima do antigo.

O estado, os pontos e o log são mantidos. Se a atualização falhar, o Windows Installer devolve a versão anterior.

## Desinstalar

1. Remova a atribuição do perfil. O Intune tira as configurações dos dispositivos, e o motor para de criar pontos.
2. No aplicativo, passe o grupo de **Required** para **Uninstall**.

Se você instalou de outra forma, remova a atribuição dela e execute `scripts\Uninstall-RestorePointManager.ps1` como script de plataforma, com as mesmas opções.

| Removido | Mantido |
| --- | --- |
| O programa, a tarefa agendada e a origem de eventos | Os pontos de restauração: eles pertencem ao Windows |
| O log e o estado salvo | A Proteção do Sistema e o limite de disco dela, como estão |
| | Os valores das políticas, que pertencem ao Intune ou à Política de Grupo |

Se você instalar o aplicativo de novo, o motor encontra os pontos dele [pelo nome](Arquitetura#quais-pontos-são-dele), e eles voltam a contar para a quantidade e a idade máximas.

Para apagar também os pontos de um dispositivo: **Proteção do Sistema** > **Configurar** > **Excluir**. Isso apaga **todos** os pontos, inclusive os do Windows.
