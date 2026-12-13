[English](Intune-Deployment-Step-by-Step) · **Português (Brasil)**

# Implantação no Intune passo a passo

Este manual leva você dos arquivos baixados até o primeiro ponto de restauração em um dispositivo piloto. São cerca de 15 minutos no portal. Os prints vêm de um tenant real; nomes do tenant, contas e objetos sem relação foram removidos. As marcas vermelhas numeradas mostram onde clicar, em ordem. O portal aparece em inglês; os nomes em português dos menus estão entre parênteses quando ajudam.

| Parte | O quê | Tempo |
| --- | --- | --- |
| [1](#parte-1-importar-o-admx) | Importar o ADMX e o ADML | 3 min |
| [2](#parte-2-criar-o-perfil-de-configuração) | Criar o perfil de configuração | 7 min |
| [3](#parte-3-instalar-o-motor-com-um-script-de-plataforma) | Instalar o motor | 3 min |
| [4](#parte-4-conferir-o-dispositivo-piloto) | Conferir o dispositivo piloto | após a próxima sincronização |

Antes de começar: crie um **grupo de dispositivos** para o piloto (por exemplo *RPM - Piloto*) com um ou dois dispositivos Windows 10/11 e baixe os arquivos listados em [Requisitos](Requisitos#arquivos-necessários).

## Parte 1. Importar o ADMX

1. Abra o [Centro de administração do Intune](https://intune.microsoft.com) > **Devices** (Dispositivos) > **Configuration** (Configuração) > aba **Import ADMX** > **Import**.
2. **ADMX file**: `policies/RestorePointManager.admx` (1).
3. **ADML file for the default language**: `policies/intune-pt-BR/RestorePointManager.adml` para as configurações em português, ou `policies/en-US/RestorePointManager.adml` para inglês (2). O Intune aceita um único ADML, nesse campo; o conteúdo pode estar em outro idioma.
4. **Next** (3).

![ADMX e ADML selecionados](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/01-admx-import-files.png)

5. Confira o resumo e clique em **Create**.

![Revisão da importação do ADMX](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/02-admx-import-review.png)

6. Clique em **Refresh** até o **RestorePointManager.admx** ficar com o status **Available** (normalmente menos de um minuto).

![ADMX importado com status Available](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/03-admx-imported-available.png)

> Se o status for *Upload failed*, veja [Importação do ADMX no Intune](Importacao-do-ADMX-no-Intune#erros-na-importação).

## Parte 2. Criar o perfil de configuração

1. **Devices** > **Configuration** > aba **Policies** > **Create** > **New policy**.
2. **Platform**: *Windows 10 and later* (1). **Profile type**: *Templates* (2). Escolha **Imported Administrative templates** (3) e clique em **Create** (4).

![Criar perfil com Imported Administrative templates](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/04-profile-create-imported-templates.png)

3. **Basics**: dê um nome (1), por exemplo *RPM - Ponto diário*, e uma descrição (2) que diga o que ele faz. **Next** (3).

![Nome e descrição do perfil](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/05-profile-basics.png)

4. **Configuration settings**: abra **Computer Configuration** > **Jornada 365** > **Restore Point Manager** (1) (com o ADML em português: **Pontos de Restauração**). As seis configurações aparecem à direita (2).

![As seis configurações](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/06-profile-settings-list.png)

### 2.1 Ativar pontos de restauração agendados (obrigatória)

Clique na configuração, marque **Enabled** (1) e **OK** (2). É a chave geral: sem ela nada acontece.

![Ativar pontos de restauração agendados](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/07-setting-enable.png)

### 2.2 Nome do ponto de restauração

Marque **Enabled** (1) e defina o nome (2):

| Campo | Exemplo | Resultado |
| --- | --- | --- |
| Modelo do nome | `Intune - {DATA} {HORA}` | |
| Formato da data | `dd/MM/yyyy` | |
| Formato da hora | `HH:mm` | `Intune - 12/12/2026 12:00` |
| Tipo | Alteração de configurações do sistema (recomendado) | |

Clique em **OK** (3). Todos os marcadores e códigos de formato estão em [Nome do ponto de restauração](Nome-do-Ponto-de-Restauracao). No print, o ADML em inglês traz o padrão `Intune - {DATE} {TIME}` com `yyyy-MM-dd`; os dois funcionam.

![Nome do ponto de restauração](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/08-setting-name.png)

### 2.3 Frequência dos pontos de restauração

Marque **Enabled** (1) e escolha a **Frequência** (2):

![Opções de frequência](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/09-setting-frequency-options.png)

Para um ponto diário ao meio-dia: **Diariamente** (1), **Horário** `12:00` (2). Deixe *Criar também a cada inicialização* (3) desmarcado, a menos que queira também um ponto após cada reinício. **OK** (4).

![Diariamente às 12:00](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/10-setting-frequency-daily.png)

Campos que não se aplicam à frequência escolhida são ignorados (por exemplo, *Dia da semana* quando a frequência é diária). Veja [Frequência e agendamento](Frequencia-e-Agendamento).

### 2.4 Ativar a Proteção do Sistema na unidade do Windows

Recomendada: muitos dispositivos novos vêm com a Proteção do Sistema desligada, e aí o Windows recusa todo ponto. Marque **Enabled** (1), defina **Uso máximo do disco** em `10` % (2) e **OK** (3).

![Proteção do Sistema com 10 %](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/11-setting-system-protection.png)

### 2.5 Quantidade máxima de pontos mantidos

Marque **Enabled** (1), defina `10` (2) e **OK** (3). Só os pontos criados por esta solução contam e são removidos; os do Windows Update e de instaladores nunca são tocados.

![Retenção de 10 pontos](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/12-setting-retention.png)

### 2.6 Condições para criar pontos de restauração

Marque **Enabled** (1), marque **Não criar na bateria** (2) e defina **Pular se houve um ponto nos últimos N minutos** em `60` (3). **OK** (4).

![Condições](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/13-setting-conditions.png)

### 2.7 Revisar e atribuir

5. As seis configurações agora mostram **Enabled** (1). **Next** (2) e depois **Next** em *Scope tags*.

![As seis configurações habilitadas](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/14-profile-all-enabled.png)

6. **Assignments**: **Add groups** (1) e escolha o grupo de dispositivos piloto. **Next** (2).

![Atribuições](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/15-profile-assignments.png)

> Atribua a **grupos de dispositivos**. As configurações são de computador; um grupo de usuários também funciona, mas só aplica depois que um usuário do grupo entra no dispositivo.

7. **Review + create**: confira as configurações (1) e clique em **Create** (2).

![Revisão do perfil](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/16-profile-review.png)

8. O perfil aparece na lista.

![Perfil criado](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/17-profile-created.png)

## Parte 3. Instalar o motor com um script de plataforma

O perfil só grava configurações no registro. Quem as lê é o motor. Instale-o com um script de plataforma (qualquer licença) ou com Correções (veja [Opções de instalação do motor](Opcoes-de-Instalacao-do-Motor)).

1. **Devices** > **Scripts and remediations** > aba **Platform scripts** > **Add** > **Windows 10 and later**.
2. **Basics**: nome (1), por exemplo *RPM - Instalação do motor*, e descrição (2). **Next** (3).

![Nome e descrição do script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/19-script-basics.png)

3. **Script settings**:

| Configuração | Valor | Por quê |
| --- | --- | --- |
| Script location (1) | `scripts/Install-RestorePointManager.ps1` | O instalador, com o motor embutido |
| Run this script using the logged on credentials (2) | **No** | Precisa rodar como SYSTEM |
| Enforce script signature check (3) | **No** | O script não é assinado (assine se os seus dispositivos exigirem) |
| Run script in 64 bit PowerShell Host (4) | **Yes** | A tarefa e o registro precisam ser gravados na visão de 64 bits (o script também se relança em 64 bits) |

**Next** (5).

![Configurações do script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/20-script-settings.png)

4. **Assignments**: o mesmo grupo de dispositivos do perfil. **Next**.
5. **Review + create**: confira as configurações (1) e clique em **Create** (2).

![Revisão do script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/21-script-review.png)

6. O script aparece na lista.

![Script criado](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/22-script-created.png)

## Parte 4. Conferir o dispositivo piloto

O perfil e o script chegam na próxima sincronização do Intune (force em **Configurações** > **Contas** > **Acessar trabalho ou escola** > *Informações* > **Sincronizar**, ou com **Sync** na página do dispositivo no Intune). O script de plataforma roda uma vez; a tarefa agendada faz a primeira verificação logo após a instalação.

No dispositivo, em um PowerShell elevado:

```powershell
Get-ItemProperty HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager     # a política
Get-ScheduledTask -TaskPath \Jornada365\ -TaskName RestorePointManager        # o motor
Get-ItemProperty HKLM:\SOFTWARE\Jornada365\RestorePointManager\State         # último resultado
Get-ComputerRestorePoint | Select-Object SequenceNumber, Description, CreationTime
```

A primeira verificação após a instalação cria um ponto (`LastResult = Created`, motivo `FirstRun`). Os próximos seguem a frequência. Lista completa em [Conferindo um dispositivo](Conferindo-um-Dispositivo). Com o piloto aprovado, adicione os grupos de produção ao perfil e ao script.
