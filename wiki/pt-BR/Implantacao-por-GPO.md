[English](Group-Policy-Deployment) · **Português (Brasil)**

# Implantação por GPO

O mesmo ADMX funciona na Política de Grupo do Active Directory.

1. Copie os modelos para o Central Store:
   * `policies/RestorePointManager.admx` → `\\<domínio>\SYSVOL\<domínio>\Policies\PolicyDefinitions\`
   * `policies/pt-BR/RestorePointManager.adml` → `...\PolicyDefinitions\pt-BR\`
   * `policies/en-US/RestorePointManager.adml` → `...\PolicyDefinitions\en-US\` (sempre copie o en-US também: é o idioma de reserva dos editores)
2. No Gerenciamento de Política de Grupo, edite uma GPO vinculada à OU dos computadores: **Configuração do Computador** > **Políticas** > **Modelos Administrativos** > **Jornada 365** > **Pontos de Restauração**.
3. Configure as políticas conforme a [Referência das políticas](Referencia-das-Politicas).
4. Instale o motor com um **script de inicialização** do computador (aba PowerShell) que execute `Install-RestorePointManager.ps1`, ou com sua ferramenta de distribuição, como SYSTEM, em 64 bits.

Não use `policies/intune-pt-BR/` no Central Store: é uma cópia do ADML pt-BR só para o campo de upload do Intune.

## Teste local sem domínio

Em um único dispositivo você pode gravar os valores direto (PowerShell elevado) para testar o motor:

```powershell
$k = 'HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager'
New-Item $k -Force | Out-Null
New-ItemProperty $k -Name Enabled -Value 1 -PropertyType DWord -Force | Out-Null
New-ItemProperty $k -Name EnsureSystemProtection -Value 1 -PropertyType DWord -Force | Out-Null
New-ItemProperty $k -Name MaxStoragePercent -Value 10 -PropertyType DWord -Force | Out-Null
```

Valores gravados à mão são sobrescritos na próxima vez que o Intune ou a GPO aplicar uma política nessa chave.
