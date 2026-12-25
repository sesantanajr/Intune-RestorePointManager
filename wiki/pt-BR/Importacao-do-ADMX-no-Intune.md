[English](Intune-ADMX-Import) · **Português (Brasil)**

# Importação do ADMX no Intune

As etapas, com prints, estão na [parte 1 do passo a passo](Implantacao-no-Intune-Passo-a-Passo#parte-1-importar-as-políticas). Esta página tem os detalhes.

## Qual ADML escolher

O ADMX diz quais configurações existem. O ADML tem os textos delas e, por isso, decide o idioma das configurações no centro de administração do Intune:

| Idioma | ADML |
| --- | --- |
| Português (Brasil) | `policies\pt-BR\RestorePointManager.adml` |
| Inglês | `policies\en-US\RestorePointManager.adml` |

O Intune guarda **um** ADML para cada ADMX e sempre o chama de *en-US*, seja qual for o idioma. O idioma não muda nada nos dispositivos.

## Qual ADMX escolher

| Tenant | Importe |
| --- | --- |
| Novo | `policies\RestorePointManager.admx`: todas as políticas |
| Já tem o ADMX da versão 1.0, com perfis | `policies\extras\RestorePointManagerExtras.admx`: só as [cinco políticas novas](Atualizacao-e-Desinstalacao#as-políticas-novas) |

## Limites do Intune

A importação é um [recurso em versão prévia do Intune](https://learn.microsoft.com/intune/device-configuration/settings-catalog/import-custom-admx-templates):

- Até 20 arquivos ADMX por tenant, de até 1 MB cada.
- Um ADMX importado não pode ser atualizado. É preciso apagá-lo, junto com os perfis que o usam, e importar de novo.
- As configurações ficam em **Templates** > **Imported Administrative templates**. Elas não aparecem no catálogo de configurações.

Estes arquivos não precisam de nenhum outro ADMX e só usam os tipos de configuração que o Intune aceita.

## Erros na importação

| O que você vê | Causa | Solução |
| --- | --- | --- |
| *Upload failed*, com uma mensagem sobre o namespace ou sobre configurações que já existem | Este ADMX, ou a versão 1.0 dele, já foi importado | Fique com o que você tem e adicione o [arquivo extra](Atualizacao-e-Desinstalacao#as-políticas-novas), ou apague-o e importe de novo |
| *Upload failed*, por outro motivo | O ADMX e o ADML são de versões diferentes, ou foram alterados à mão | Pegue os dois do mesmo zip, sem alterações |
| O status fica em *In progress* | O Intune ainda está trabalhando | Espere alguns minutos e selecione **Refresh** |
| As configurações não aparecem em um perfil novo | A importação ainda não está *Available*, ou você está no catálogo de configurações | Espere, e escolha **Templates** > **Imported Administrative templates** |
| Não é possível apagar o ADMX | Um perfil o usa | Apague antes o perfil |
| A importação não é possível, ou o botão está desabilitado | A sua função não permite | *Policy and Profile Manager* ou *Intune Administrator* |
