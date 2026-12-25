[English](Group-Policy-Deployment) · **Português (Brasil)**

# Implantação por Política de Grupo

O mesmo ADMX e o mesmo MSI funcionam com o Active Directory.

## 1. Copie as políticas para o Repositório Central

Da pasta `policies` do [zip](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) para `\\<domínio>\SYSVOL\<domínio>\Policies\PolicyDefinitions`:

| Arquivo | Pasta |
| --- | --- |
| `RestorePointManager.admx` | `PolicyDefinitions` |
| `pt-BR\RestorePointManager.adml` | `PolicyDefinitions\pt-BR`, para consoles em português |
| `en-US\RestorePointManager.adml` | `PolicyDefinitions\en-US` |

Sem um Repositório Central, use `C:\Windows\PolicyDefinitions` no computador em que você edita as políticas. Não copie a pasta `extras`: ela é só para o Intune.

**Já usa a versão 1.0?** Troque os arquivos. As GPOs mantêm as configurações e mostram as políticas novas.

## 2. Crie a GPO

1. No **Gerenciamento de Política de Grupo**, crie uma GPO e vincule-a à unidade organizacional dos computadores.
2. Edite: **Configuração do Computador** > **Políticas** > **Modelos Administrativos** > **Jornada 365** > **Pontos de Restauração**.
3. Habilite **Ativar pontos de restauração agendados** e as outras políticas que você quiser. A [referência das políticas](Referencia-das-Politicas) explica cada uma, e há [combinações prontas](Perfis-de-Referencia).

## 3. Instale o MSI

Com a ferramenta que você já tem, como o Configuration Manager:

```text
msiexec /i RestorePointManager-x64.msi /qn
```

Sem uma ferramenta, use a mesma GPO:

1. Copie o MSI para um compartilhamento que *Computadores do Domínio* possam ler.
2. **Configuração do Computador** > **Políticas** > **Configurações de Software** > **Instalação de software** > **Novo** > **Pacote**. Digite o caminho de rede completo, como `\\servidor\compartilhamento\RestorePointManager-x64.msi`, em vez de procurar em uma pasta local, e escolha **Atribuído**.
3. Os computadores o instalam na próxima vez que iniciarem. Dispositivos ARM precisam de outra GPO, com o MSI ARM64.

Os testes automáticos do projeto instalam o MSI com o `msiexec`. Experimente a instalação de software da Política de Grupo primeiro em um computador.

## 4. Confira um computador

```powershell
gpupdate /target:computer
& "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe" status
```

A página [conferindo um dispositivo](Conferindo-um-Dispositivo) explica o resultado.

## Teste sem domínio

Em um computador de teste, instale o MSI e abra o **Editor de Política de Grupo Local** (`gpedit.msc`), depois de copiar o ADMX e o ADML para `C:\Windows\PolicyDefinitions`. Ou grave os valores direto, em um PowerShell elevado:

```powershell
$key = 'HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager'
New-Item $key -Force | Out-Null
Set-ItemProperty $key Enabled 1 -Type DWord
Set-ItemProperty $key EnsureSystemProtection 1 -Type DWord
Set-ItemProperty $key MaxStoragePercent 10 -Type DWord
```

Para terminar o teste, apague a chave: `Remove-Item $key`.
