[English](Intune-Deployment-Step-by-Step) · **Português (Brasil)**

# Implantação no Intune passo a passo

Do download até um ponto de restauração em um dispositivo piloto: cerca de 20 minutos no portal, mais o tempo de sincronização dos dispositivos.

> Os menus e campos do portal estão em inglês, como aparecem na tela com esse idioma. Os prints são da versão 1.0 das políticas, em um tenant real, sem os nomes dele. Eles mostram seis configurações; a versão 2.0 tem onze. As seis mantiveram o nome e o lugar. Os números vermelhos mostram onde clicar.

| Parte | O quê |
| --- | --- |
| [1](#parte-1-importar-as-políticas) | Importar as políticas (ADMX e ADML) |
| [2](#parte-2-criar-o-perfil) | Criar e atribuir o perfil |
| [3](#parte-3-adicionar-o-aplicativo) | Adicionar o aplicativo |
| [4](#parte-4-conferir-o-dispositivo-piloto) | Conferir o dispositivo piloto |

## Antes de começar

- **Baixe** o [zip do último release](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) e extraia. Os caminhos abaixo ficam dentro da pasta `Intune-RestorePointManager-<versão>`.
- **Função**: *Intune Administrator*, ou *Policy and Profile Manager* junto com *Application Manager*.
- **Grupo piloto**: um grupo de dispositivos com alguns Windows 10 ou 11, por exemplo *RPM - Piloto*.
- **Já tem a versão 1.0 no tenant?** Siga [a partir da versão 1.0](Atualizacao-e-Desinstalacao#a-partir-da-versão-10). A maior parte do trabalho já está feita.

## Parte 1. Importar as políticas

1. No [centro de administração do Intune](https://intune.microsoft.com), abra **Devices** > **Configuration** > **Import ADMX** > **Import**.
2. **ADMX file** (1): `policies\RestorePointManager.admx`.
3. **ADML file for the default language** (2): `policies\pt-BR\RestorePointManager.adml`. Para as configurações em inglês, como nos prints, use `policies\en-US\RestorePointManager.adml`. O Intune aceita um dos dois.
4. **Next** (3).

![ADMX e ADML selecionados](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/01-admx-import-files.png)

5. Confira os nomes (1) e selecione **Create** (2).

![Revisão da importação](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/02-admx-import-review.png)

6. Selecione **Refresh** até o **RestorePointManager.admx** ficar **Available**. Costuma levar menos de um minuto.

![O ADMX importado está disponível](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/03-admx-imported-available.png)

O upload falhou? Veja [erros na importação](Importacao-do-ADMX-no-Intune#erros-na-importação).

## Parte 2. Criar o perfil

1. **Devices** > **Configuration** > **Policies** > **Create** > **New policy**.
2. **Platform** *Windows 10 and later* (1) e **Profile type** *Templates* (2). Pesquise `Imported`, escolha **Imported Administrative templates** (3) e selecione **Create** (4).

![Novo perfil com Imported Administrative templates](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/04-profile-create-imported-templates.png)

3. **Basics**: um nome (1), por exemplo *Restore Point Manager - Diário*, e uma descrição (2). **Next** (3).

![Nome e descrição do perfil](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/05-profile-basics.png)

4. **Configuration settings**: abra **Computer Configuration** > **Jornada 365** > **Pontos de Restauração** (1; no print, *Restore Point Manager*). As configurações ficam à direita (2).

![As configurações do Restore Point Manager](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/06-profile-settings-list.png)

5. Configure estas. Cada uma já vem com valores sensatos, então normalmente basta escolher **Enabled**, olhar os valores e selecionar **OK**.

| Configuração | Sugestão para um piloto |
| --- | --- |
| [Ativar pontos de restauração agendados](Referencia-das-Politicas#ativar-pontos-de-restauração-agendados) | **Enabled**. É a única obrigatória. |
| [Nome do ponto de restauração](Referencia-das-Politicas#nome-do-ponto-de-restauração) | Enabled, `Intune - {DATA} {HORA}` |
| [Frequência dos pontos de restauração](Referencia-das-Politicas#frequência-dos-pontos-de-restauração) | Enabled, *Diariamente* às `12:00` |
| [Ativar a Proteção do Sistema na unidade do Windows](Referencia-das-Politicas#ativar-a-proteção-do-sistema-na-unidade-do-windows) | **Enabled**, `10` %. Muitos dispositivos vêm com a Proteção do Sistema desligada, e aí o Windows pode recusar todos os pontos. |
| [Quantidade máxima de pontos mantidos](Referencia-das-Politicas#quantidade-máxima-de-pontos-mantidos) | Enabled, `10` |
| [Condições para criar pontos de restauração](Referencia-das-Politicas#condições-para-criar-pontos-de-restauração) | Enabled: não criar na bateria, pular se houve um nos últimos `60` minutos |

As outras cinco podem esperar: [distribuir em um período](Referencia-das-Politicas#distribuir-os-pontos-de-restauração-em-um-período), [sob demanda](Referencia-das-Politicas#criar-um-ponto-de-restauração-agora-sob-demanda), [espaço livre mínimo](Referencia-das-Politicas#espaço-livre-mínimo-na-unidade-do-windows), [idade máxima](Referencia-das-Politicas#idade-máxima-dos-pontos-mantidos) e [log detalhado](Referencia-das-Politicas#gravar-um-log-detalhado).

<details>
<summary><b>Prints de cada configuração</b></summary>

**Ativar pontos de restauração agendados**

![Ativar pontos de restauração agendados](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/07-setting-enable.png)

**Nome do ponto de restauração**

![Nome do ponto de restauração](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/08-setting-name.png)

**Frequência dos pontos de restauração**: as opções, e diariamente às 12:00

![Opções de frequência](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/09-setting-frequency-options.png)

![Diariamente às 12:00](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/10-setting-frequency-daily.png)

**Ativar a Proteção do Sistema na unidade do Windows**

![Proteção do Sistema com 10%](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/11-setting-system-protection.png)

**Quantidade máxima de pontos mantidos**

![Mantendo 10 pontos](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/12-setting-retention.png)

**Condições para criar pontos de restauração**

![Condições](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/13-setting-conditions.png)

</details>

6. As configurações que você definiu mostram **Enabled** (1). **Next** (2), e **Next** de novo em *Scope tags*.

![Configurações habilitadas](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/14-profile-all-enabled.png)

7. **Assignments**: **Add groups** (1), escolha o grupo de dispositivos piloto, **Next** (2).

![Atribuições](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/15-profile-assignments.png)

8. **Review + create**: confira as configurações (1) e selecione **Create** (2).

![Revisão do perfil](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/16-profile-review.png)

## Parte 3. Adicionar o aplicativo

O perfil só grava configurações no dispositivo. O aplicativo tem o motor que as lê.

1. Abra **Apps** > **All apps** > **Create**. No tipo do aplicativo, escolha **Windows app (Win32)** e clique em **Select**.
2. **App information** > **Select app package file**: `installers\RestorePointManager-x64.intunewin`. O nome e o editor são preenchidos. Um nome como *Restore Point Manager (x64)* ajuda quando você também tem dispositivos ARM.
3. **Program**:

| Campo | Valor |
| --- | --- |
| Install command | `msiexec /i "RestorePointManager-x64.msi" /qn` |
| Uninstall command | O que o portal preencheu: `msiexec /x "{...}" /qn` |
| Allow available uninstall | No |
| Install behavior | **System** |
| Device restart behavior | **No specific action**. O aplicativo nunca precisa reiniciar o dispositivo. |

4. **Requirements**: arquitetura **x64**, sistema operacional mínimo **Windows 10 1809**.
5. **Detection rules** > **Manually configure detection rules** > **Add**. Se o portal adicionou uma regra MSI, apague-a.

| Campo | Valor |
| --- | --- |
| Rule type | **File** |
| Path | `C:\Program Files\Jornada365\RestorePointManager` |
| File or folder | `RestorePointManager.exe` |
| Detection method | **String (version)** |
| Operator | **Greater than or equal to** |
| Value | `2.0.0` |
| Associated with a 32-bit app on 64-bit clients | **No** |

Com esta regra o Intune instala o aplicativo de novo se alguém apagar o programa. Uma regra MSI não perceberia, porque o produto continuaria registrado no Windows.

6. **Dependencies** e **Supersedence**: nada.
7. **Assignments** > **Required** > **Add group**: o mesmo grupo de dispositivos piloto. Para não mostrar notificações ao usuário, escolha *Hide all toast notifications*.
8. **Review + create** > **Create**.

**Dispositivos com processador ARM**: repita esta parte com `RestorePointManager-arm64.intunewin`, `RestorePointManager-arm64.msi` e a arquitetura **ARM64**. Os dois aplicativos podem ter o mesmo grupo: cada dispositivo instala só o da sua arquitetura.

Seu tenant não usa aplicativos Win32? Há [outras formas de instalar](Opcoes-de-Instalacao-do-Motor).

## Parte 4. Conferir o dispositivo piloto

### Quanto tempo leva

| O quê | Quando |
| --- | --- |
| Perfil | Na próxima sincronização do dispositivo, normalmente em minutos. Para apressar: **Sync** na página do dispositivo no Intune, ou no dispositivo em **Configurações** > **Contas** > **Acessar trabalho ou escola**. |
| Aplicativo | A Intune Management Extension procura aplicativos novos a cada hora e depois de reiniciar. Para apressar em um dispositivo piloto: reinicie o serviço *Microsoft Intune Management Extension*. |
| Primeiro ponto | Quando os dois tiverem chegado: logo depois da instalação, ou até 15 minutos depois que a política chegar. |

### No Intune

- Perfil: **Devices** > **Configuration** > o perfil. O dispositivo mostra *Succeeded*.
- Aplicativo: **Apps** > **All apps** > o aplicativo > **Device install status**. O dispositivo mostra *Installed*.

### No dispositivo

Em um PowerShell elevado:

```powershell
& "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe" status
```

```text
Restore Point Manager 2.0.0

Health              Healthy
Policy              every day at 12:00
Last restore point  Intune - 24/12/2026 10:07 (2026-12-24 10:07:31)
Next restore point  2026-12-24 12:00:00
Last result         Created (2026-12-24 10:07:39)
                    Restore point "Intune - 24/12/2026 10:07" created (sequence 12).
Last check          2026-12-24 10:07:31
Created here        1 restore point still on this device
Windows             Windows 11 Enterprise 25H2 (26200.10251)
```

O primeiro ponto é criado na hora e tem o horário daquele momento. Dali em diante vale o agendamento.

Apareceu outra coisa? O `diagnose` confere tudo que um ponto de restauração precisa e diz o que corrigir:

```powershell
& "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe" diagnose
```

O significado de cada resultado está em [conferindo um dispositivo](Conferindo-um-Dispositivo#resultados).

### Expandir

1. Deixe o piloto rodando por alguns dias.
2. Adicione um grupo maior, por exemplo 10% dos dispositivos, ao perfil **e** ao aplicativo. Acompanhe o uso do disco.
3. Adicione os outros grupos. Com muitos dispositivos ou máquinas virtuais, [distribua os pontos em um período](Referencia-das-Politicas#distribuir-os-pontos-de-restauração-em-um-período).

Para acompanhar a saúde de todos os dispositivos em um só relatório, use as [Remediations](Opcoes-de-Instalacao-do-Motor#remediations-relatório-e-reparo).
