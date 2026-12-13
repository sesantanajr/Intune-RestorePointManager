# Intune Restore Point Manager

[English](README.md) | **Português (Brasil)**

Pontos de Restauração do Sistema agendados em dispositivos Windows gerenciados pelo Microsoft Intune,
configurados **só por política ADMX/ADML** (Modelos Administrativos importados) ou por Política de Grupo.

- Nome do ponto com **prefixo + data + hora** no formato que você escolher (`Intune - 12/12/2026 14:30`).
- **Frequência**: a cada N horas, diária, semanal, mensal ou a cada inicialização, com recuperação
  automática se o dispositivo estava desligado.
- Liga a **Proteção do Sistema** na unidade do Windows e limita o espaço em disco (opcional).
- **Retenção**: apaga só os pontos antigos criados pela solução; nunca os do Windows.
- **Nenhum software de terceiros**: Windows PowerShell 5.1, Agendador de Tarefas, WMI (`SystemRestore`),
  `vssadmin` e `srclient.dll`, todos nativos do Windows.

## Como funciona

```text
Intune (Modelos Administrativos importados)
   │  grava a política no registro
   ▼
HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager   ← única fonte de configuração
   │  lida a cada 15 min e 5 min após a inicialização
   ▼
Tarefa Agendada \Jornada365\RestorePointManager (SYSTEM)
   └─ %ProgramData%\Jornada365\RestorePointManager\RestorePointManager.ps1
        ├─ decide se um ponto é devido (frequência, bateria, ponto recente)
        ├─ SystemRestore.CreateRestorePoint (WMI nativo) com o nome resolvido
        ├─ grava o estado em HKLM\SOFTWARE\Jornada365\RestorePointManager\State
        └─ log em ...\Logs e eventos no log Aplicativo (origem RestorePointManager)
```

**Por que existe uma tarefa agendada?** O Windows não tem nenhum valor de registro que crie pontos de
restauração em um horário com um nome personalizado: o registro só guarda configurações. Alguém precisa
ler a política e chamar a API de Restauração do Sistema, e o jeito mais nativo é uma Tarefa Agendada do
próprio Windows executando o PowerShell do próprio Windows. A tarefa não tem configuração própria: tudo
vem do ADMX, e mudar a política no Intune muda o comportamento na próxima verificação.

**Limite de 24 horas do Windows.** Por padrão o Windows ignora um novo ponto se já existe outro com menos
de 24 horas (`SystemRestorePointCreationFrequency`, 1440 min). O motor zera esse valor só durante a sua
chamada e devolve o valor original logo depois, então os instaladores e o Windows Update continuam com o
comportamento padrão.

## Conteúdo

| Caminho | Para quê |
| --- | --- |
| `policies/RestorePointManager.admx` | Definições da política (autocontido, sem dependência do `Windows.admx`) |
| `policies/en-US/RestorePointManager.adml` | Textos em inglês (Política de Grupo e Intune) |
| `policies/pt-BR/RestorePointManager.adml` | Textos em português (Política de Grupo, Central Store) |
| `policies/intune-pt-BR/RestorePointManager.adml` | O mesmo ADML pt-BR, para enviar ao Intune e ver o painel em português |
| `scripts/Install-RestorePointManager.ps1` | Instala/atualiza o motor (script de plataforma ou correção do Intune) |
| `scripts/Detect-RestorePointManager.ps1` | Script de detecção de Correções (Remediations), também serve como relatório |
| `scripts/Uninstall-RestorePointManager.ps1` | Remove o motor (mantém os pontos já criados) |
| `src/` | Fonte do motor e dos modelos; `python3 tools/build.py` gera `scripts/` |

## Implantação no Intune

### 1. Importar o ADMX

1. [Centro de administração do Intune](https://intune.microsoft.com) > **Dispositivos** > **Configuração** >
   aba **Importar ADMX** > **Importar**.
2. Arquivo ADMX: `policies/RestorePointManager.admx`.
3. Arquivo ADML: `policies/en-US/RestorePointManager.adml` (painel em inglês) **ou**
   `policies/intune-pt-BR/RestorePointManager.adml` (painel em português). A importação do Intune só aceita
   um ADML, na vaga en-US; o conteúdo pode estar em português.
4. Aguarde o status **Disponível**.

### 2. Criar o perfil com as configurações

1. **Dispositivos** > **Configuração** > **Criar** > **Nova política** > Plataforma **Windows 10 e posterior** >
   Tipo **Modelos** > **Modelos Administrativos importados (Versão prévia)**.
2. Em **Configuração do Computador** > **Jornada 365** > **Pontos de Restauração** (ou
   **Restore Point Manager** com o ADML em inglês), configure:

| Política | Exemplo |
| --- | --- |
| Ativar pontos de restauração agendados | **Habilitado** (obrigatório) |
| Nome do ponto de restauração | Modelo `Intune - {DATA} {HORA}`, data `dd/MM/yyyy`, hora `HH:mm` |
| Frequência dos pontos de restauração | Diariamente, `12:00` (ou semanal/mensal/a cada N horas/a cada inicialização) |
| Ativar a Proteção do Sistema na unidade do Windows | Habilitado, uso máximo `10` % |
| Quantidade máxima de pontos mantidos | `10` (0 = sem limite) |
| Condições para criar pontos de restauração | Não criar na bateria; pular se houve ponto nos últimos `60` min |

3. Atribua a um grupo de dispositivos.

### 3. Instalar o motor (escolha uma opção)

**Opção A, script de plataforma (qualquer licença do Intune)**: **Dispositivos** > **Scripts e correções** >
**Scripts de plataforma** > **Adicionar** > **Windows 10 e posterior**:

- Script: `scripts/Install-RestorePointManager.ps1`
- Executar este script usando as credenciais conectadas: **Não** (roda como SYSTEM)
- Impor verificação de assinatura do script: **Não**
- Executar script no host do PowerShell de 64 bits: **Sim**
- Atribua ao mesmo grupo do perfil.

**Opção B, Correções (Remediations; exige Windows Enterprise E3/E5 ou equivalente)**: **Dispositivos** >
**Scripts e correções** > **Correções** > **Criar**:

- Script de detecção: `scripts/Detect-RestorePointManager.ps1`
- Script de correção: `scripts/Install-RestorePointManager.ps1`
- Executar com as credenciais conectadas: **Não**; assinatura: **Não**; PowerShell de 64 bits: **Sim**
- Agendamento: diário. A detecção reinstala o motor se ele sumir, for alterado ou ficar desatualizado, e a
  coluna **Saída da detecção antes da correção** mostra o último resultado e o último ponto criado.

A ordem não importa: sem política o motor não faz nada (`NotEnabled`); sem motor a política só fica no
registro.

## Nome do ponto

| Marcador | Valor |
| --- | --- |
| `{DATA}` ou `{DATE}` | Data no **Formato da data** |
| `{HORA}` ou `{TIME}` | Hora no **Formato da hora** |
| `{COMPUTADOR}` ou `{COMPUTER}` | Nome do dispositivo |

Os formatos são do .NET com cultura invariável (`/` e `:` ficam como digitados). Exemplos:

| Modelo | Data | Hora | Resultado |
| --- | --- | --- | --- |
| `Intune - {DATA} {HORA}` | `dd/MM/yyyy` | `HH:mm` | `Intune - 12/12/2026 14:30` |
| `Ponto {DATA}` | `yyyy-MM-dd` | `HH:mm` | `Ponto 2026-12-12` |
| `TI {COMPUTADOR} {DATA} {HORA}` | `dd-MM-yy` | `HH'h'mm` | `TI PC-0042 12-12-26 14h30` |
| `Antes da manutenção` | `dd/MM/yyyy` | `HH:mm` | `Antes da manutenção 12/12/2026 14:30` (data e hora acrescentadas) |

## Valores no registro

Chave: `HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager`

| Valor | Tipo | Padrão (não configurado) | Significado |
| --- | --- | --- | --- |
| `Enabled` | DWORD | 0 | 1 = criar pontos |
| `NameTemplate` | SZ | `Intune - {DATE} {TIME}` | Modelo do nome |
| `DateFormat` / `TimeFormat` | SZ | `yyyy-MM-dd` / `HH:mm` | Formatos |
| `RestorePointType` | DWORD | 12 | 12 = alteração de configurações, 0 = instalação de aplicativo |
| `Frequency` | DWORD | 2 | 1 = a cada N horas, 2 = diária, 3 = semanal, 4 = mensal, 5 = a cada inicialização |
| `IntervalHours` | DWORD | 24 | 1-720 |
| `TimeOfDay` | SZ | `12:00` | HH:mm local |
| `DayOfWeek` | DWORD | 1 | 0 = domingo ... 6 = sábado |
| `DayOfMonth` | DWORD | 1 | 1-31 (último dia em meses mais curtos) |
| `CreateAtStartup` | DWORD | 0 | 1 = também a cada inicialização |
| `EnsureSystemProtection` | DWORD | 0 | 1 = ligar a Proteção do Sistema |
| `MaxStoragePercent` | DWORD | 0 | 1-100 % do disco; 0 = não alterar |
| `MaxRestorePoints` | DWORD | 0 | 0-64; 0 = sem limite |
| `SkipOnBattery` | DWORD | 0 | 1 = esperar a tomada |
| `SkipIfRecentMinutes` | DWORD | 0 | 0-10080 |

Para testar sem o Intune (PowerShell como administrador):

```powershell
$k = 'HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager'
New-Item $k -Force | Out-Null
New-ItemProperty $k -Name Enabled -Value 1 -PropertyType DWord -Force
New-ItemProperty $k -Name NameTemplate -Value 'Teste {DATA} {HORA}' -PropertyType String -Force
New-ItemProperty $k -Name DateFormat -Value 'dd/MM/yyyy' -PropertyType String -Force
New-ItemProperty $k -Name EnsureSystemProtection -Value 1 -PropertyType DWord -Force
.\scripts\Install-RestorePointManager.ps1
```

## Verificar no dispositivo

- Pontos: `rstrui.exe` ou `Get-ComputerRestorePoint`.
- Estado: `Get-ItemProperty HKLM:\SOFTWARE\Jornada365\RestorePointManager\State`
  (`LastResult`, `LastMessage`, `LastRun`, `LastCreatedName`, `LastCreatedTime`).
- Log: `%ProgramData%\Jornada365\RestorePointManager\Logs\RestorePointManager.log`.
- Eventos: Visualizador de Eventos > Logs do Windows > Aplicativo, origem `RestorePointManager`
  (1000 criado, 1001 falhou, 1002 removido pela retenção, 1003 pulado por ponto recente).
- Criar um ponto agora, ignorando o agendamento:
  `powershell -ExecutionPolicy Bypass -File "$env:ProgramData\Jornada365\RestorePointManager\RestorePointManager.ps1" -Force`

| `LastResult` | Significado |
| --- | --- |
| `Created` | Ponto criado |
| `NotDue` | Nada a fazer agora |
| `NotEnabled` | Política "Ativar pontos de restauração agendados" não habilitada |
| `WaitingForACPower` | Ponto devido, esperando a tomada |
| `SkippedRecentRestorePoint` | Já havia um ponto recente; o período foi considerado cumprido |
| `DisabledByWindowsPolicy` | A Restauração do Sistema está desligada por política do Windows (`DisableSR`) |
| `Failed` | O Windows recusou o ponto (veja `LastMessage`; quase sempre a Proteção do Sistema desligada) |

## Limitações conhecidas

- **Só Windows 10/11 cliente.** A Restauração do Sistema não existe no Windows Server.
- **Precisão de até 15 minutos**: o motor verifica a cada 15 minutos.
- **Inicialização rápida**: "Desligar" com a Inicialização Rápida não é uma inicialização nova; a frequência
  "a cada inicialização" só conta reinícios e inicializações completas.
- **Política de execução AllSigned por GPO** (`MachinePolicy`) bloqueia scripts sem assinatura, mesmo com
  `-ExecutionPolicy Bypass`; assine os scripts nesse cenário.
- Ponto de restauração **não é backup**: guarda sistema, drivers, programas e registro, não os arquivos do usuário.
- A importação de ADMX do Intune aceita só um ADML (vaga en-US); por isso existe `policies/intune-pt-BR`.
- Validado no CI (Windows Server 2025): instalação, ACL, tarefa como SYSTEM, detecção, desinstalação e a
  lógica de agendamento/nome. A criação real de ponto precisa de Windows 10/11 cliente: teste em um
  dispositivo piloto antes de ampliar a atribuição.

## Desenvolvimento

```bash
python3 tools/build.py            # gera scripts/ a partir de src/
python3 tools/build.py --check    # CI: falha se scripts/ estiver desatualizado
python3 -m unittest discover -s tests -v
```

```powershell
Invoke-Pester .\tests\RestorePointManager.Tests.ps1 -Output Detailed   # unitários
Invoke-Pester .\tests\Install.E2E.Tests.ps1 -Output Detailed           # altera a máquina; como administrador
```

## Licença

MIT. Sérgio Sant'Ana Júnior / Jornada 365.
