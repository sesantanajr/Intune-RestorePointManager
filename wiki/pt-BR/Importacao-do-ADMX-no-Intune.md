[English](Intune-ADMX-Import) · **Português (Brasil)**

# Importação do ADMX no Intune

Os *Modelos Administrativos importados* do Intune (ingestão de ADMX personalizado) permitem enviar o seu próprio par ADMX/ADML e configurá-lo como qualquer Modelo Administrativo nativo.

## Qual ADML enviar

O Intune aceita **um ADML**, no campo *ADML file for the default language* (en-US). O **conteúdo** desse ADML decide o idioma das configurações no portal:

| Configurações no portal em | Envie |
| --- | --- |
| Português (Brasil) | `policies/intune-pt-BR/RestorePointManager.adml` |
| Inglês | `policies/en-US/RestorePointManager.adml` |

Os dois gravam exatamente os mesmos valores no registro. Dá para trocar depois: apague a importação (só quando nenhum perfil a usa) e importe de novo com o outro ADML.

## Passos

Veja [Implantação no Intune passo a passo, parte 1](Implantacao-no-Intune-Passo-a-Passo#parte-1-importar-o-admx).

![Importação do ADMX](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/01-admx-import-files.png)

## Por que este ADMX importa sem erro

O Intune rejeita muitos ADMX. Este foi feito para as regras dele:

* **Autocontido**: sem referências `<using>` ao `Windows.admx` e com a própria definição de `supportedOn`. Nada precisa ser importado antes.
* **Caminho de registro permitido**: o Intune bloqueia ADMX que gravam em `SOFTWARE\Policies\Microsoft\*` ou `SOFTWARE\Microsoft\*`; este grava só em `SOFTWARE\Policies\Jornada365\RestorePointManager\`.
* Namespace único `Jornada365.Policies.RestorePointManager` e prefixo `j365rp`.
* Validado por uma importação real (status **Available**) e pelos testes estáticos no CI.

## Erros na importação

| Sintoma | Causa | Correção |
| --- | --- | --- |
| *Upload failed* logo após importar | Outro arquivo ou um ADMX editado | Use os arquivos da release sem alteração; o ADML precisa ser da mesma versão do ADMX |
| Erro dizendo que o namespace ou o arquivo já existe | Uma importação anterior deste ADMX | Atualize a importação existente ou apague-a (só quando nenhum perfil a usa) |
| As configurações não aparecem em **Imported Administrative templates** | A importação ainda está *In progress* | Clique em **Refresh** até ficar **Available** |
| Não consigo apagar a importação | Um perfil a usa | Apague ou edite o perfil antes |

## Atualizando para uma nova versão do ADMX

As releases mantêm o ADMX compatível sempre que possível, então a maioria das atualizações muda só os scripts. Quando uma release muda o ADMX:

* Se o portal mostrar a ação **Replace** na importação **RestorePointManager.admx**, use-a: os perfis mantêm os valores das configurações que continuam existindo.
* Caso contrário, o Intune só apaga uma importação que nenhum perfil usa: anote os valores do perfil, apague o perfil, apague a importação, importe os arquivos novos e crie o perfil de novo.

O [changelog](https://github.com/sesantanajr/Intune-RestorePointManager/blob/main/CHANGELOG.md) informa quando o ADMX mudou.
