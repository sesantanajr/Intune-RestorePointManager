[English](Requirements) · **Português (Brasil)**

# Requisitos

## Dispositivos

| Item | Requisito |
| --- | --- |
| Sistema operacional | Windows 10 versão 1809 ou posterior ou Windows 11, edições cliente (Pro, Enterprise, Education). A Restauração do Sistema não existe no Windows Server. |
| PowerShell | Windows PowerShell 5.1 (nativo). Não precisa do PowerShell 7. |
| Serviços | Cópias de Sombra de Volume (`VSS`) e Provedor de Cópias de Sombra de Software da Microsoft não podem estar desabilitados. |
| Disco | Espaço livre na unidade do Windows para as cópias de sombra; a configuração de [Proteção do Sistema](Referencia-das-Politicas#4-ativar-a-proteção-do-sistema-na-unidade-do-windows) pode reservá-lo. |
| Políticas | A Restauração do Sistema não pode estar desligada pela política do Windows *Desativar a Restauração do Sistema* (`DisableSR`). |
| Política de execução | Uma política de execução `AllSigned` por GPO bloqueia scripts não assinados; nesse caso, assine os scripts. |

## Tenant

| Item | Requisito |
| --- | --- |
| Função no Intune | Policy and Profile Manager (ou Administrador do Intune) para importar o ADMX e criar o perfil e o script. |
| Licença para o script de plataforma | Qualquer licença do Intune. |
| Licença para Correções (opcional) | Windows Enterprise E3/E5, Education A3/A5 ou equivalentes do Windows 365/AVD, **e** a *verificação de licença do Windows* ligada em **Administração do locatário** > **Conectores e tokens** > **Dados do Windows**. |
| Dispositivos | Registrados, ingressados no Entra ou híbridos, em um grupo de dispositivos. |

![Correções exigem a verificação de licença do Windows](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/18-remediations-license-prereq.png)

*Quando a verificação de licença está desligada, o Intune mostra este aviso na página de Correções (Remediations). Nesse caso use o [script de plataforma](Opcoes-de-Instalacao-do-Motor).*

## Arquivos necessários

Todos estão em um único zip: **[baixar a última versão](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip)**. Ou pegue-os no ramo `main`:

| Arquivo | Onde é usado |
| --- | --- |
| `policies/RestorePointManager.admx` | Importação de ADMX no Intune / Central Store da GPO |
| `policies/en-US/RestorePointManager.adml` | Importação no Intune (interface em inglês) |
| `policies/intune-pt-BR/RestorePointManager.adml` | Importação no Intune (interface em português) |
| `scripts/Install-RestorePointManager.ps1` | Script de plataforma ou script de correção |
| `scripts/Detect-RestorePointManager.ps1` | Script de detecção das Correções |
| `scripts/Uninstall-RestorePointManager.ps1` | Remoção |
