[English](Requirements) · **Português (Brasil)**

# Requisitos

## Dispositivos

| Item | Requisito |
| --- | --- |
| Windows | Windows 10 versão 1809 ou posterior, ou Windows 11, nas edições Pro, Enterprise ou Education. O Windows Server não tem Restauração do Sistema. |
| Processador | x64 ou ARM64. Não há versão para Windows de 32 bits. |
| Serviços | *Cópias de Sombra de Volume* (`VSS`) e *Provedor de Cópia de Sombra de Software da Microsoft* (`swprv`) não podem estar desativados. Eles iniciam sozinhos quando necessário. |
| Disco | Espaço livre na unidade do Windows. O Windows precisa de pelo menos 300 MB para os pontos; de 5 a 10% da unidade é um bom limite. |
| Políticas do Windows | *Desativar a Restauração do Sistema* não pode estar habilitada em outro perfil ou GPO. |
| Controle de aplicativos | O programa não é assinado. Se os dispositivos usam o App Control for Business, o AppLocker ou regras de redução da superfície de ataque, leia antes [o programa não é assinado](Modelo-de-Seguranca#o-programa-não-é-assinado). |

O programa não precisa de PowerShell nem de .NET, e não usa a rede.

## Tenant

| Para | Você precisa de |
| --- | --- |
| Importar o ADMX e criar o perfil | A função *Policy and Profile Manager* ou *Intune Administrator* |
| Adicionar o aplicativo Win32 | A função *Application Manager* ou *Intune Administrator* |
| Usar as Remediations (opcional) | Windows Enterprise E3 ou E5, Education A3 ou A5, ou Windows VDA por usuário, e a confirmação da licença do Windows ligada em **Tenant administration** > **Connectors and tokens** > **Windows data** |
| Atribuir | Um grupo de dispositivos. As políticas são de computador, não de usuário. |

Os aplicativos Win32 são instalados pela Intune Management Extension, que o próprio Intune coloca no dispositivo. Os dispositivos precisam ter ingresso no Microsoft Entra, ingresso híbrido ou registro.

## Arquivos

Está tudo em [um zip](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip):

| Arquivo | Usado em |
| --- | --- |
| `installers\RestorePointManager-x64.intunewin`, `-arm64.intunewin` | [Aplicativo Win32 do Intune](Implantacao-no-Intune-Passo-a-Passo#parte-3-adicionar-o-aplicativo) |
| `installers\RestorePointManager-x64.msi`, `-arm64.msi` | [Outras ferramentas](Opcoes-de-Instalacao-do-Motor), ou um único dispositivo |
| `policies\RestorePointManager.admx` | Importação no Intune, ou Repositório Central da Diretiva de Grupo |
| `policies\pt-BR\RestorePointManager.adml` | O mesmo, para um console em português |
| `policies\en-US\RestorePointManager.adml` | O mesmo, para um console em inglês |
| `policies\extras\` | Só para tenants que [já têm o ADMX da 1.0](Atualizacao-e-Desinstalacao#as-políticas-novas) |
| `scripts\Install-RestorePointManager.ps1` | Script de plataforma ou Remediation, no lugar do aplicativo Win32 |
| `scripts\Detect-RestorePointManager.ps1` | [Remediation](Opcoes-de-Instalacao-do-Motor#remediations-relatório-e-reparo): relatório e reparo |
| `scripts\Uninstall-RestorePointManager.ps1` | Remoção por script |
