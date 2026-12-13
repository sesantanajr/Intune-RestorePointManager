<p align="center">
  <img src="assets/branding/hero-banner.png" alt="Intune Restore Point Manager: pontos de restauração agendados do Windows configurados só por uma política ADMX no Microsoft Intune" width="100%">
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Português (Brasil)</b> · <a href="https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Inicio"><b>Wiki</b></a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licença: MIT" src="https://img.shields.io/badge/licen%C3%A7a-MIT-blue.svg"></a>
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0B5F73">
  <img alt="Windows PowerShell 5.1" src="https://img.shields.io/badge/PowerShell-5.1-14B8A6">
  <img alt="Microsoft Intune" src="https://img.shields.io/badge/Microsoft%20Intune-ADMX-0B1F33">
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip"><img src="assets/branding/download-button.pt-BR.png" alt="Baixar a última versão" width="380"></a>
  <br>
  <sub>Um zip com o ADMX, os ADMLs (inglês, português e o da interface em português do Intune) e os scripts de instalação, detecção e desinstalação. <a href="https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest">Notas da versão e SHA-256</a>.</sub>
</p>

O **Intune Restore Point Manager** cria pontos de restauração do Windows de forma agendada em dispositivos gerenciados pelo Microsoft Intune ou por GPO. Tudo é configurado em uma **política ADMX/ADML**: o nome do ponto com data e hora, a frequência, a Proteção do Sistema, a retenção e as condições. **Sem software de terceiros**: uma tarefa agendada nativa executa o Windows PowerShell nativo e chama a API nativa da Restauração do Sistema.

| | |
| --- | --- |
| 🕒 **Nome com data e hora** | `Intune - {DATA} {HORA}` com os seus formatos → `Intune - 12/12/2026 12:00` |
| 🔁 **Frequência** | A cada N horas, diária, semanal, mensal ou a cada inicialização, com recuperação quando o dispositivo estava desligado |
| 🛡️ **Proteção do Sistema** | Liga na unidade do Windows e define o limite de disco |
| 🧹 **Retenção** | Mantém os últimos N pontos que criou; nunca apaga os do Windows |
| 🔋 **Condições** | Espera a tomada; pula quando já existe um ponto recente |
| 📊 **Relatórios** | Estado no registro, log, eventos no log Aplicativo, saída da detecção nas Correções |

## Início rápido

> Manual completo com print de cada clique: **[Implantação no Intune passo a passo](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Implantacao-no-Intune-Passo-a-Passo)**.

**0. Baixe** o [zip da última versão](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) e extraia.

**1. Importe o ADMX.** **Devices** > **Configuration** > **Import ADMX** > **Import**: `policies/RestorePointManager.admx` mais `policies/intune-pt-BR/RestorePointManager.adml` (configurações em português) ou `policies/en-US/RestorePointManager.adml` (inglês). Aguarde **Available**.

<p align="center"><img src="docs/images/intune/03-admx-imported-available.png" alt="ADMX importado com status Available" width="88%"></p>

**2. Crie o perfil.** **Create** > **New policy** > *Windows 10 and later* > *Templates* > **Imported Administrative templates**. Em **Computer Configuration** > **Jornada 365** > **Pontos de Restauração** (ou *Restore Point Manager* com o ADML em inglês), habilite as seis configurações:

<p align="center"><img src="docs/images/intune/14-profile-all-enabled.png" alt="As seis configurações habilitadas" width="88%"></p>

| Configuração | Exemplo |
| --- | --- |
| Ativar pontos de restauração agendados | **Habilitado** (obrigatória) |
| Nome do ponto de restauração | `Intune - {DATA} {HORA}`, data `dd/MM/yyyy`, hora `HH:mm` |
| Frequência dos pontos de restauração | Diariamente às `12:00` |
| Ativar a Proteção do Sistema na unidade do Windows | Habilitado, `10` % |
| Quantidade máxima de pontos mantidos | `10` |
| Condições para criar pontos de restauração | Não criar na bateria; pular se houve um nos últimos `60` min |

**3. Instale o motor.** **Scripts and remediations** > **Platform scripts** > **Add**: `scripts/Install-RestorePointManager.ps1`, credenciais do usuário **No**, verificação de assinatura **No**, 64 bits **Yes**. Ou use [Correções](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Opcoes-de-Instalacao-do-Motor) para autorreparo e relatório.

<p align="center"><img src="docs/images/intune/20-script-settings.png" alt="Configurações do script de plataforma" width="88%"></p>

**4. Confira um dispositivo piloto.** Após a próxima sincronização, `Get-ComputerRestorePoint` lista `Intune - 12/12/2026 12:00` e `HKLM\SOFTWARE\Jornada365\RestorePointManager\State` mostra `LastResult = Created`.

## Como funciona

<p align="center"><img src="docs/images/diagrams/architecture-pt.png" alt="Arquitetura: o perfil do Intune grava a política, uma tarefa agendada executa o motor, o motor cria o ponto" width="92%"></p>

O Windows não tem um valor de registro que crie pontos agendados com nome personalizado; o registro só guarda configurações. Por isso o perfil grava a política em `HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager` e uma tarefa agendada nativa (`\Jornada365\RestorePointManager`, como SYSTEM, 5 minutos após a inicialização e a cada 15 minutos) executa o motor que a lê. A tarefa não tem configuração própria: mude a política no Intune e a próxima verificação já segue.

<details>
<summary><b>O que o motor decide em cada verificação</b></summary>

<p align="center"><img src="docs/images/diagrams/decision-flow-pt.png" alt="Fluxo de decisão do motor" width="88%"></p>

O Windows ignora um novo ponto quando outro tem menos de 24 horas (`SystemRestorePointCreationFrequency`). O motor libera esse limite só durante a própria chamada e o restaura logo depois, então o Windows Update e os instaladores mantêm o comportamento padrão.
</details>

## Documentação

| | |
| --- | --- |
| 🚀 [Implantação no Intune passo a passo](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Implantacao-no-Intune-Passo-a-Passo) | Importação, perfil, motor e piloto, com 21 prints |
| ⚙️ [Referência das políticas](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Referencia-das-Politicas) | O que cada configuração faz, valores e registro |
| 🏷️ [Nome do ponto de restauração](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Nome-do-Ponto-de-Restauracao) | Marcadores, formatos de data e hora, exemplos |
| 📅 [Frequência e agendamento](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Frequencia-e-Agendamento) | Cada frequência, recuperação, precisão |
| 🧩 [Perfis de referência](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Perfis-de-Referencia) | Combinações prontas para escritório, notebooks, TI, quiosques |
| 🔎 [Conferindo um dispositivo](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Conferindo-um-Dispositivo) | Estado, log, eventos e resultados |
| 🛠️ [Solução de problemas](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Solucao-de-Problemas) | Sintomas, causas e correções |
| 🔐 [Modelo de segurança](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Modelo-de-Seguranca) | Identidade, ACLs, integridade, limites |

## Conteúdo

| Caminho | Finalidade |
| --- | --- |
| `policies/RestorePointManager.admx` | Definições das políticas (autocontido, sem depender do `Windows.admx`) |
| `policies/en-US/RestorePointManager.adml` | Textos em inglês (Intune e GPO) |
| `policies/pt-BR/RestorePointManager.adml` | Textos em português (Central Store da GPO) |
| `policies/intune-pt-BR/RestorePointManager.adml` | O mesmo ADML pt-BR, para enviar ao Intune com interface em português |
| `scripts/Install-RestorePointManager.ps1` | Instala ou atualiza o motor (script de plataforma ou correção) |
| `scripts/Detect-RestorePointManager.ps1` | Script de detecção das Correções, também um relatório de status |
| `scripts/Uninstall-RestorePointManager.ps1` | Remove o motor (mantém os pontos existentes) |
| `src/` | Fontes do motor e dos modelos; `python3 tools/build.py` gera `scripts/` |
| `wiki/` | Fonte da wiki (inglês e português) |

## Requisitos e limites

* Windows 10 1809 ou posterior e Windows 11, edições cliente. A Restauração do Sistema não existe no Windows Server.
* Até 15 minutos de atraso em relação ao horário; agendamento na hora local do dispositivo.
* Ponto de restauração **não é backup**: cobre arquivos de sistema, drivers, programas e registro, não os arquivos do usuário.
* Validado no CI em Windows Server 2025 (instalação, ACL, tarefa, detecção, desinstalação, lógica de agendamento e nome) e por uma importação real do ADMX no Intune. A criação do ponto precisa de um Windows 10/11 cliente: comece por um grupo piloto.

Mais em [Limitações conhecidas](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Limitacoes-Conhecidas).

## Desenvolvimento

```bash
python3 tools/build.py --check && python3 -m unittest discover -s tests -v
python3 tools/check_links.py
```

Veja [Compilando o código](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Compilando-o-Codigo).

## Licença

[MIT](LICENSE) · Sérgio Sant'Ana Júnior. Criado para a comunidade [Jornada 365](https://jornada365.cloud). Sem vínculo com a Microsoft.
