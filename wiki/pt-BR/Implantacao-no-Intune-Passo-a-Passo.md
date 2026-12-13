[English](Intune-Deployment-Step-by-Step) · **Português (Brasil)**

# Implantação no Intune passo a passo

Do zip baixado até um ponto de restauração conferido em um dispositivo piloto: uns 15 minutos no portal e uma sincronização. As marcas vermelhas numeradas nos prints mostram onde clicar, em ordem. Os prints vêm de um tenant real; nomes do tenant, contas e objetos sem relação foram removidos, e nada foi atribuído lá (por isso aparecem *No groups selected* e *Assigned: No*).

**Convenção:** os nomes de menus e campos do portal estão em inglês, como aparecem na tela. Os prints usam o ADML em inglês; com o ADML em português, as configurações aparecem em **Jornada 365** > **Pontos de Restauração**, com os mesmos campos traduzidos.

## Antes de começar

- [ ] **Baixe** o [zip da última versão](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) e extraia. Ele cria `Intune-RestorePointManager-<versão>\`; os caminhos abaixo partem dessa pasta.
- [ ] **Função**: Administrador do Intune, ou Policy and Profile Manager.
- [ ] **Grupo piloto**: um grupo de dispositivos (por exemplo *RPM - Piloto*) com um ou dois dispositivos Windows 10 1809+ ou Windows 11 (Pro, Enterprise ou Education).
- [ ] **Ordem**: siga as partes na ordem. A ordem não é crítica (sem a política o motor espera; sem o motor a política só fica no registro), mas assim o primeiro ponto sai mais rápido.

| Parte | O quê | Tempo |
| --- | --- | --- |
| [1](#parte-1-importar-o-admx) | Importar o ADMX e o ADML | 3 min |
| [2](#parte-2-criar-e-atribuir-o-perfil) | Criar e atribuir o perfil | 7 min |
| [3](#parte-3-instalar-o-motor) | Instalar o motor (script de plataforma) | 3 min |
| [4](#parte-4-conferir-o-dispositivo-piloto) | Conferir o dispositivo piloto | depois que o dispositivo sincronizar (minutos a algumas horas) |

## Parte 1. Importar o ADMX

1. [Centro de administração do Intune](https://intune.microsoft.com) > **Devices** > **Configuration** > aba **Import ADMX** > **Import**.
2. **ADMX file**: `policies\RestorePointManager.admx` (1).
3. **ADML file for the default language** (2): `policies\intune-pt-BR\RestorePointManager.adml` para as configurações em português, ou `policies\en-US\RestorePointManager.adml` para inglês. O Intune aceita um único ADML, sempre nesse campo.
4. **Next** (3).

![ADMX e ADML selecionados](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/01-admx-import-files.png)

5. Confira o resumo (1) e clique em **Create** (2).

![Revisão da importação do ADMX](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/02-admx-import-review.png)

6. Clique em **Refresh** até o **RestorePointManager.admx** ficar **Available**, normalmente em menos de um minuto.

![ADMX importado com status Available](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/03-admx-imported-available.png)

> **Upload failed?** Veja [erros na importação](Importacao-do-ADMX-no-Intune#erros-na-importação).

## Parte 2. Criar e atribuir o perfil

1. **Devices** > **Configuration** > aba **Policies** > **Create** > **New policy**.
2. **Platform** *Windows 10 and later* (1), **Profile type** *Templates* (2). Digite `Imported` na busca, escolha **Imported Administrative templates** (3) e clique em **Create** (4).

![Criar perfil com Imported Administrative templates](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/04-profile-create-imported-templates.png)

3. **Basics**: um nome (1), por exemplo *Restore Point Manager - Diário*, e uma descrição (2). **Next** (3).

![Nome e descrição do perfil](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/05-profile-basics.png)

4. **Configuration settings**: abra **Computer Configuration** > **Jornada 365** > **Restore Point Manager** (ou **Pontos de Restauração**) (1). As seis configurações aparecem à direita, em ordem alfabética (2).

![As seis configurações](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/06-profile-settings-list.png)

5. Configure as seis como abaixo. **Os campos já vêm preenchidos com os valores recomendados**: em cada configuração normalmente basta marcar **Enabled**, conferir e clicar em **OK**.

### 2a. Ativar pontos de restauração agendados (obrigatória)

**Enabled** (1) > **OK** (2). É a chave geral: sem ela nada é criado.

![Ativar pontos de restauração agendados](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/07-setting-enable.png)

### 2b. Nome do ponto de restauração

**Enabled** (1). Mantenha ou altere os campos (2) e clique em **OK** (3).

| Campo | Valor preenchido (ADML em português) | Resultado |
| --- | --- | --- |
| Modelo do nome | `Intune - {DATA} {HORA}` | `Intune - 12/12/2026 12:00` |
| Formato da data | `dd/MM/yyyy` | |
| Formato da hora | `HH:mm` | |
| Tipo | Alteração de configurações do sistema (recomendado) | |

Com o ADML em inglês (como no print) o padrão é `Intune - {DATE} {TIME}` com `yyyy-MM-dd`; os dois funcionam. Outros marcadores e formatos: [Nome do ponto de restauração](Nome-do-Ponto-de-Restauracao).

![Nome do ponto de restauração](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/08-setting-name.png)

### 2c. Frequência dos pontos de restauração

**Enabled** (1) e escolha a **Frequência** (2): a cada N horas, diária, semanal, mensal ou a cada inicialização.

![Opções de frequência](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/09-setting-frequency-options.png)

Para um ponto por dia ao meio-dia: **Diariamente** (1), **Horário** `12:00` (2), *Criar também a cada inicialização* desmarcado (3), **OK** (4). Campos que não se aplicam à frequência escolhida são ignorados.

![Diariamente às 12:00](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/10-setting-frequency-daily.png)

### 2d. Ativar a Proteção do Sistema na unidade do Windows (recomendada)

Muitos dispositivos vêm com a Proteção do Sistema desligada, e aí o Windows recusa todo ponto. **Enabled** (1), **Uso máximo do disco** `10` (2), **OK** (3).

![Proteção do Sistema com 10%](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/11-setting-system-protection.png)

### 2e. Quantidade máxima de pontos mantidos

**Enabled** (1), `10` (2), **OK** (3). Só os pontos criados por esta solução contam e são apagados; os do Windows Update e de instaladores nunca são tocados.

![Retenção de 10 pontos](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/12-setting-retention.png)

### 2f. Condições para criar pontos de restauração

**Enabled** (1). Deixe **Não criar na bateria** marcado (2); ele já vem marcado. Mude **Pular se houve um ponto nos últimos N minutos** de `0` para `60` (3). **OK** (4).

![Condições](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/13-setting-conditions.png)

### 2g. Atribuir e criar

1. As seis configurações mostram **Enabled** (1). **Next** (2) e depois **Next** em *Scope tags*.

![As seis configurações habilitadas](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/14-profile-all-enabled.png)

2. **Assignments**: em *Included groups* clique em **Add groups** (1), selecione o grupo de dispositivos piloto e **Next** (2). Use um grupo de **dispositivos**: são configurações de computador.

![Atribuições](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/15-profile-assignments.png)

3. **Review + create**: confira as configurações (1; role para ver as seis) e clique em **Create** (2).

![Revisão do perfil](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/16-profile-review.png)

4. O perfil aparece na lista.

![Perfil criado](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/17-profile-created.png)

## Parte 3. Instalar o motor

O perfil só grava configurações; quem as lê é o motor. Esta parte usa um script de plataforma, que funciona com qualquer licença do Intune. Para autorreparo e relatório com Correções (*Remediations*), veja [Opções de instalação do motor](Opcoes-de-Instalacao-do-Motor).

1. **Devices** > **Scripts and remediations** > aba **Platform scripts** > **Add** > **Windows 10 and later**.
2. **Basics**: um nome (1), por exemplo *Restore Point Manager - Motor*, e uma descrição (2). **Next** (3).

![Nome e descrição do script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/19-script-basics.png)

3. **Script settings** e depois **Next** (5):

| # | Configuração | Valor |
| --- | --- | --- |
| 1 | Script location | `scripts\Install-RestorePointManager.ps1` |
| 2 | Run this script using the logged on credentials | **No** (roda como SYSTEM) |
| 3 | Enforce script signature check | **No** (o script não é assinado) |
| 4 | Run script in 64 bit PowerShell Host | **Yes** |

![Configurações do script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/20-script-settings.png)

4. **Assignments**: **Add groups** > o mesmo grupo de dispositivos piloto > **Next**.
5. **Review + add**: confira as configurações (1) e clique em **Create** (2).

![Revisão do script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/21-script-review.png)

6. O script aparece na lista.

![Script criado](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/22-script-created.png)

## Parte 4. Conferir o dispositivo piloto

### Quanto esperar

| O quê | Quando |
| --- | --- |
| Perfil (política no registro) | No próximo contato do dispositivo, normalmente minutos. Acelere com **Sync** na página do dispositivo no Intune ou, no dispositivo: **Configurações** > **Contas** > **Acessar trabalho ou escola** > a conta > **Informações** > **Sincronizar**. |
| Script de plataforma (motor) | No próximo contato da Intune Management Extension: depois de um reinício do dispositivo ou no ciclo periódico dela (pode levar algumas horas). Para acelerar no piloto, reinicie o serviço *Microsoft Intune Management Extension*. |
| Primeiro ponto | Na primeira verificação do motor depois que os dois chegaram: logo após a instalação, ou no máximo 15 minutos depois que a política chegar. |

### Conferir no Intune

* Perfil: **Devices** > **Configuration** > o perfil > **Device status** (ou o dispositivo > **Device configuration**): *Succeeded*.
* Script: **Devices** > **Scripts and remediations** > **Platform scripts** > o script > **Device status**: *Success*.

### Conferir no dispositivo (PowerShell elevado)

```powershell
Get-ItemProperty HKLM:\SOFTWARE\Jornada365\RestorePointManager\State | Format-List LastRun, LastResult, LastMessage
Get-ComputerRestorePoint | Format-Table SequenceNumber, CreationTime, Description
```

O sucesso fica assim (o primeiro ponto leva a hora da primeira verificação, não 12:00):

```text
LastRun     : 2026-12-12T10:07:31.4521877-03:00
LastResult  : Created
LastMessage : Restore point "Intune - 12/12/2026 10:07" created (sequence 12).

SequenceNumber CreationTime        Description
-------------- ------------        -----------
            12 12/12/2026 10:07:35 Intune - 12/12/2026 10:07
```

Depois o agendamento assume: num perfil diário às 12:00 o próximo é `Intune - 12/12/2026 12:00`.

**Outro resultado?** `NotEnabled`: a política ainda não chegou (sincronize e espere 15 minutos). `WaitingForACPower`: o notebook está na bateria. `SkippedRecentRestorePoint`: outro ponto tinha menos de 60 minutos. Para o resto: [valores de LastResult](Conferindo-um-Dispositivo#valores-de-lastresult) e [Solução de problemas](Solucao-de-Problemas).

**Quer a prova agora?** Isto cria um ponto na hora, ignorando o agendamento e as condições (a política precisa estar habilitada):

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$env:ProgramData\Jornada365\RestorePointManager\RestorePointManager.ps1" -Force
```

### Ampliar

Com o piloto aprovado, adicione os grupos de produção **aos dois**: perfil e script. Ondas sugeridas e outras configurações: [Perfis de referência](Perfis-de-Referencia).
