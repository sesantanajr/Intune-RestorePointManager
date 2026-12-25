[English](Engine-Deployment-Options) · **Português (Brasil)**

# Formas de instalar

O perfil só grava configurações. O programa que as lê é instalado uma vez em cada dispositivo, de uma destas formas:

| | Aplicativo Win32 | Remediation | Script de plataforma | MSI com outra ferramenta |
| --- | --- | --- | --- | --- |
| Melhor para | **Quase todo mundo** | Tenants com a licença, que também querem um relatório de saúde | Tenants que não usam aplicativos Win32 | Política de Grupo, Configuration Manager, outro MDM |
| Acesso do dispositivo à Internet | Só ao Intune | github.com | github.com | Conforme a ferramenta |
| Instala de novo se alguém remover | Sim, em cerca de 24 horas | Sim, no agendamento dela | Não | Depende da ferramenta |
| Relatório | Instalado ou não | Saúde, último resultado e último ponto de cada dispositivo | Se o script executou | Depende da ferramenta |
| Licença do Windows | Qualquer uma | Enterprise E3/E5, Education A3/A5 ou VDA | Qualquer uma | Qualquer uma |

Todas instalam o mesmo MSI, então você pode trocar de uma para outra quando quiser.

Uma boa combinação: instalar com o **aplicativo Win32** e usar a **Remediation só para o relatório**, sem o script de correção.

## Aplicativo Win32

[Parte 3 do passo a passo](Implantacao-no-Intune-Passo-a-Passo#parte-3-adicionar-o-aplicativo).

## Remediations: relatório e reparo

As [Remediations](https://learn.microsoft.com/intune/device-management/tools/deploy-remediations) executam um script de detecção de forma agendada e, quando ele encontra um problema, um segundo script que o corrige.

**Devices** > **Scripts and remediations** > **Create**:

| Configuração | Valor |
| --- | --- |
| Detection script file | `scripts\Detect-RestorePointManager.ps1` |
| Remediation script file | `scripts\Install-RestorePointManager.ps1`. Deixe vazio se você só quer o relatório. |
| Run this script using the logged-on credentials | **No** |
| Enforce script signature check | **No** |
| Run script in 64-bit PowerShell | **Yes** |
| Schedule | Daily |

O script de detecção escreve uma linha para cada dispositivo. Para vê-la, abra a Remediation > **Device status** > **Columns** > **Pre-remediation detection output**:

| Saída | Significado |
| --- | --- |
| `Healthy \| 2.0.0 \| Result: Created \| Last check: … \| Last restore point: Intune - 24/12/2026 12:00 (…)` | Está tudo bem |
| `Waiting \| 2.0.0 \| Result: WaitingForACPower \| …` | Está na hora de um ponto, e ele espera uma condição |
| `Off \| 2.0.0 \| Result: NotEnabled \| …` | Instalado, mas a política não chegou |
| `Problem \| 2.0.0 \| Result: Failed \| …` | Alguém deve olhar o dispositivo. O fim da linha diz por quê, por exemplo que o Windows recusou o último ponto ou que a tarefa agendada não existe. |
| `Not installed`, `Not up to date: version …` | O script de correção instala ou atualiza |

As três primeiras aparecem como *Without issues* e as outras como *With issues*. O **Export** gera um arquivo CSV com todos os dispositivos.

Se este aviso aparecer, alguém com a função *Intune Administrator* precisa confirmar que a sua organização tem uma das licenças, em **Tenant administration** > **Connectors and tokens** > **Windows data**:

![As Remediations exigem licença](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/18-remediations-license-prereq.png)

## Script de plataforma

O `Install-RestorePointManager.ps1` baixa do release no GitHub o MSI para o processador do dispositivo, confere o SHA-256 e instala. O Intune o executa uma vez em cada dispositivo.

**Devices** > **Scripts and remediations** > **Platform scripts** > **Add** > **Windows 10 and later**:

1. Um nome, por exemplo *Restore Point Manager 2.0*:

![Nome do script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/19-script-basics.png)

2. Script `scripts\Install-RestorePointManager.ps1`, credenciais do usuário **No**, verificação de assinatura **No**, PowerShell de 64 bits **Yes**:

![Configurações do script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/20-script-settings.png)

3. Atribua ao grupo de dispositivos, revise e crie:

![Revisão do script](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/21-script-review.png)

O log é `%SystemRoot%\Logs\RestorePointManager\Setup.log`.

## MSI com outra ferramenta

| Tarefa | Comando |
| --- | --- |
| Instalar, atualizar ou reparar | `msiexec /i RestorePointManager-x64.msi /qn` |
| Desinstalar | `msiexec /x RestorePointManager-x64.msi /qn` |
| Instalar com log | `msiexec /i RestorePointManager-x64.msi /qn /l*v C:\Windows\Temp\rpm.log` |

- Instala para o dispositivo inteiro, precisa de direitos de administrador e nunca reinicia o Windows.
- O mesmo comando instala, atualiza e repara. Uma versão mais nova substitui a antiga, e uma mais antiga se recusa a substituir uma mais nova.
- Ele recusa o Windows Server, versões do Windows anteriores à 1809 e dispositivos com o outro tipo de processador.
- Código de atualização, para detecção: `{A5425F96-739D-4241-AF30-858C021389C3}`. É o mesmo em todas as versões.

## Um único dispositivo

Abra o MSI, ou execute isto em um PowerShell elevado, na pasta `scripts` do pacote:

```powershell
powershell.exe -ExecutionPolicy Bypass -File .\Install-RestorePointManager.ps1
```

Em um dispositivo sem acesso à Internet, indique o MSI:

```powershell
powershell.exe -ExecutionPolicy Bypass -File .\Install-RestorePointManager.ps1 -Msi ..\installers\RestorePointManager-x64.msi
```

## O que o instalador faz

1. Copia o programa para `C:\Program Files\Jornada365\RestorePointManager`, onde só administradores podem gravar.
2. Registra a origem dos eventos no log Aplicativo.
3. Cria a tarefa agendada `\Jornada365\Restore Point Manager`.
4. Remove a versão 1.0, se existir, e mantém os pontos dela.
5. Inicia a primeira verificação.

Se uma etapa falhar, o Windows Installer desfaz todas. Em uma atualização, a versão que já estava lá continua funcionando.
