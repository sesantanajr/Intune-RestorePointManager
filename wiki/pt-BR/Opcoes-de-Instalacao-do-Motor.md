[English](Engine-Deployment-Options) · **Português (Brasil)**

# Opções de instalação do motor

O perfil só grava a política. O **motor** (um script PowerShell e uma tarefa agendada) precisa ser instalado uma vez por dispositivo. Escolha uma das duas opções; as duas usam o mesmo `Install-RestorePointManager.ps1`.

| | Script de plataforma | Correções (Remediations) |
| --- | --- | --- |
| Licença | Qualquer licença do Intune | Windows Enterprise E3/E5 (ou equivalente) e *verificação de licença do Windows* ligada |
| Execução | Uma vez por versão do script (de novo quando você envia um arquivo novo) | Agendada (por exemplo, diária) |
| Autorreparo | Não: se alguém apagar a tarefa, ela fica apagada | Sim: a detecção reinstala quando o motor falta, foi alterado, está desatualizado ou desabilitado |
| Relatório | Status do script por dispositivo | Coluna *Pre-remediation detection output* com o último resultado e o último ponto |
| Recomendado para | Qualquer tenant, mais simples | Tenants com Correções, parques grandes |

## Opção A. Script de plataforma

**Devices** > **Scripts and remediations** > **Platform scripts** > **Add** > **Windows 10 and later**:

| Configuração | Valor |
| --- | --- |
| Script location | `scripts/Install-RestorePointManager.ps1` |
| Run this script using the logged on credentials | **No** |
| Enforce script signature check | **No** (ou **Yes** se você assinar o script) |
| Run script in 64 bit PowerShell Host | **Yes** |

![Configurações do script de plataforma](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/20-script-settings.png)

Prints passo a passo: [Implantação no Intune passo a passo, parte 3](Implantacao-no-Intune-Passo-a-Passo#parte-3-instalar-o-motor-com-um-script-de-plataforma).

## Opção B. Correções

**Devices** > **Scripts and remediations** > **Remediations** > **Create**:

| Configuração | Valor |
| --- | --- |
| Detection script file | `scripts/Detect-RestorePointManager.ps1` |
| Remediation script file | `scripts/Install-RestorePointManager.ps1` |
| Run this script using the logged-on credentials | **No** |
| Enforce script signature check | **No** |
| Run script in 64-bit PowerShell | **Yes** |
| Agendamento (na atribuição) | Diário |

### Saída da detecção

| Saída | Código | Significado |
| --- | --- | --- |
| `OK 1.0.0 \| Result: Created \| Last run: ... \| Last restore point: Intune - 12/12/2026 12:00` | 0 | Instalado e atual; a linha também serve de relatório |
| `NotInstalled: engine file missing` | 1 | A correção instala |
| `Outdated: engine x differs from y` | 1 | Motor alterado ou de outra versão; a correção reinstala |
| `NotInstalled: scheduled task ... missing` / `Disabled: ...` | 1 | A correção registra a tarefa de novo |
| `DetectionError: ...` | 1 | Erro inesperado; veja a mensagem |

No Intune, adicione a coluna **Pre-remediation detection output** ao status dos dispositivos para ver o último resultado de cada um.

![Aviso de pré-requisito das Correções](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/18-remediations-license-prereq.png)

*Se este aviso aparecer, as Correções não estão disponíveis no tenant: use a opção A.*

## O que o instalador faz

1. Se relança no PowerShell de 64 bits quando iniciado por um host de 32 bits.
2. Cria `%ProgramData%\Jornada365\RestorePointManager` com ACL reforçada (dono Administradores; SYSTEM e Administradores com controle total; Usuários com leitura e execução; sem herança). Uma junção no lugar da pasta é removida antes.
3. Grava o motor e confere o SHA-256.
4. Registra a origem de eventos `RestorePointManager` no log Aplicativo.
5. Registra a tarefa `\Jornada365\RestorePointManager` (SYSTEM, inicialização + 5 min, a cada 15 min, uma instância, limite de 1 h).
6. Grava `InstalledVersion`, `InstalledEngineSha256` e `InstalledAt` na chave de estado.
7. Inicia a tarefa uma vez (primeira verificação).

Código de saída 0 = instalado, 1 = falha (detalhes na saída e em `Logs\Install.log`). Rodar de novo é seguro: substitui o motor e a tarefa pela mesma versão.
