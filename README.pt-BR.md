<p align="center">
  <img src="assets/branding/hero-banner.png" alt="Restore Point Manager: pontos de restauração do Windows agendados e configurados por política no Intune ou na Política de Grupo" width="100%">
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Português (Brasil)</b>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest"><img alt="Último release" src="https://img.shields.io/github/v/release/sesantanajr/Intune-RestorePointManager?label=release&color=0D9488"></a>
  <a href="https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <img alt="Windows 10 e 11, x64 e ARM64" src="https://img.shields.io/badge/Windows%2010%20%7C%2011-x64%20%7C%20ARM64-0B5F73">
  <img alt="Escrito em Rust" src="https://img.shields.io/badge/motor-Rust-0B1F33">
  <a href="LICENSE"><img alt="Licença: MIT" src="https://img.shields.io/badge/licen%C3%A7a-MIT-5B7083"></a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip"><img src="assets/branding/download-button.pt-BR.png" alt="Baixar o último release" width="380"></a>
  <br>
  <sub><a href="#downloads">Todos os downloads</a> · <a href="#implantar-com-o-intune">Implantar com o Intune</a> · <a href="https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Inicio">Wiki</a> · <a href="CHANGELOG.md">O que mudou (em inglês)</a></sub>
</p>

O **Intune Restore Point Manager** cria pontos de restauração do Windows de forma agendada, nos dispositivos que você gerencia com o Microsoft Intune ou com a Política de Grupo. Quando um driver, uma atualização ou uma configuração quebra um dispositivo, existe um ponto recente para onde voltar.

Você decide tudo por **políticas ADMX**: o nome, o agendamento, quanto disco usar, quantos pontos manter e quando não criar. Um pequeno programa nativo no dispositivo lê as políticas e faz o trabalho.

## Downloads

| Arquivo | Para quê |
| --- | --- |
| **[RestorePointManager-x64.intunewin](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-x64.intunewin)** | Aplicativo Win32 do Intune, para dispositivos Intel e AMD |
| **[RestorePointManager-arm64.intunewin](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-arm64.intunewin)** | Aplicativo Win32 do Intune, para dispositivos ARM |
| [RestorePointManager-x64.msi](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-x64.msi) · [RestorePointManager-arm64.msi](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-arm64.msi) | Outras ferramentas de distribuição, ou um único dispositivo |
| [Intune-RestorePointManager.zip](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) | Tudo em um arquivo: instaladores, **políticas ADMX e ADML** e scripts |
| [Install-RestorePointManager.ps1](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Install-RestorePointManager.ps1) | Script de plataforma ou Remediation do Intune, que baixa e instala o MSI |
| [SHA256SUMS.txt](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/SHA256SUMS.txt) | Hashes dos arquivos acima |

> [!NOTE]
> O programa não é assinado com um certificado de assinatura de código. A wiki explica [como conferir se um arquivo é autêntico](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Modelo-de-Seguranca#confira-se-um-arquivo-é-autêntico) e [o que fazer em dispositivos com App Control ou regras de redução da superfície de ataque](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Modelo-de-Seguranca#o-programa-não-é-assinado).

## Implantar com o Intune

O [passo a passo](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Implantacao-no-Intune-Passo-a-Passo) tem cada clique. Em resumo:

1. **Importe as políticas.** **Devices** > **Configuration** > **Import ADMX**: `policies/RestorePointManager.admx` com `policies/pt-BR/RestorePointManager.adml`, os dois do zip.
2. **Crie o perfil.** **Create** > **New policy** > *Windows 10 and later* > *Templates* > **Imported Administrative templates**. Habilite as políticas que você quer e atribua o perfil a um grupo piloto.
3. **Adicione o aplicativo.** **Apps** > **All apps** > **Create** > **Windows app (Win32)**: `RestorePointManager-x64.intunewin`, como obrigatório, para o mesmo grupo. Na regra de detecção, use a versão do arquivo `C:\Program Files\Jornada365\RestorePointManager\RestorePointManager.exe`, maior ou igual a `2.0.0`.
4. **Confira um dispositivo**, em um prompt elevado:

```text
> "C:\Program Files\Jornada365\RestorePointManager\RestorePointManager.exe" status

Restore Point Manager 2.0.0

Health              Healthy
Policy              every day at 12:00
Last restore point  Intune - 24/12/2026 12:00 (2026-12-24 12:00:01)
Next restore point  2026-12-25 12:00:00
Last result         Created (2026-12-24 12:00:09)
                    Restore point "Intune - 24/12/2026 12:00" created (sequence 12).
Last check          2026-12-24 14:30:00
Created here        8 restore points still on this device
Windows             Windows 11 Enterprise 25H2 (26200.10251)
```

Algo não está certo? O `RestorePointManager.exe diagnose` encontra o problema e diz como corrigir.

Usa a Política de Grupo ou outra ferramenta? Veja a [implantação por Política de Grupo](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Implantacao-por-GPO) e as [outras formas de instalar](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Opcoes-de-Instalacao-do-Motor). Já usa a versão 1.0? Seus perfis continuam funcionando: veja [como atualizar](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Atualizacao-e-Desinstalacao#a-partir-da-versão-10).

## As políticas

**Configuração do Computador** > **Jornada 365** > **Pontos de Restauração**. Só a primeira é obrigatória.

| Política | O que faz | Quando não configurada |
| --- | --- | --- |
| **Ativar pontos de restauração agendados** | Chave geral | Nada é criado |
| **Nome do ponto de restauração** | Texto com data, hora, nome do dispositivo e build do Windows | `Intune - 2026-12-24 12:00` |
| **Frequência dos pontos de restauração** | A cada N horas, diária, semanal, mensal ou a cada inicialização | Todo dia às 12:00 |
| **Distribuir os pontos de restauração em um período** `2.0` | Dá a cada dispositivo um minuto próprio, por exemplo em máquinas virtuais que usam o mesmo armazenamento | Sem atraso |
| **Criar um ponto de restauração agora (sob demanda)** `2.0` | Mais um ponto em todos os dispositivos, antes de uma mudança grande | Nenhum |
| **Ativar a Proteção do Sistema na unidade do Windows** | Liga a proteção quando está desligada e limita o uso do disco | Não é alterada |
| **Espaço livre mínimo na unidade do Windows** `2.0` | Espera enquanto a unidade tiver menos do que isso | Sem mínimo |
| **Quantidade máxima de pontos mantidos** | Apaga os mais antigos que ele criou | Sem limite |
| **Idade máxima dos pontos mantidos** `2.0` | O mesmo, pela idade | Sem limite |
| **Condições para criar pontos de restauração** | Espera a tomada; pula quando há um ponto recente | Sem condições |
| **Gravar um log detalhado** `2.0` | Registra o que cada verificação decidiu e por quê | Log normal |

Valores no registro e detalhes: [referência das políticas](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Referencia-das-Politicas). Combinações prontas para escritórios, notebooks, laboratórios e quiosques: [perfis de referência](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Perfis-de-Referencia).

## Como funciona

<p align="center"><img src="docs/images/diagrams/architecture-pt.png" alt="O perfil do Intune grava a política no registro, o aplicativo Win32 instala uma tarefa agendada, a tarefa executa o motor e o motor chama a Restauração do Sistema" width="92%"></p>

Uma tarefa agendada executa o motor 5 minutos depois que o Windows inicia e a cada 15 minutos. O motor lê a política, decide e termina: nada fica na memória. Quando um ponto está previsto para antes da próxima verificação, ele espera, então 12:00 significa 12:00.

- **Só apaga o que criou.** Os pontos do Windows Update, de instaladores e de outros programas nunca são tocados.
- **Deixa o Windows como estava.** O Windows ignora um segundo ponto em menos de 24 horas. O motor libera esse limite só enquanto cria o dele, e corrige se o dispositivo for desligado nesse momento.
- **Funciona sem rede.** Não usa a rede e não envia nada a lugar nenhum.
- **Informa.** Saúde e resultados no registro, eventos no log Aplicativo e uma linha por dispositivo nas Remediations do Intune.

<details>
<summary><b>O que o motor decide em cada verificação</b></summary>

<p align="center"><img src="docs/images/diagrams/decision-flow-pt.png" alt="Fluxo de decisão do motor" width="80%"></p>

</details>

## Por que a versão 2.0 é escrita em Rust

A versão 1.0 era um script PowerShell que iniciava a cada 15 minutos, quase sempre para descobrir que não havia nada a fazer. Comparamos melhorá-lo com reescrevê-lo, e a reescrita venceu:

| | 1.0, PowerShell | 2.0, Rust |
| --- | --- | --- |
| Uma verificação sem nada a fazer | 762 ms e 118 MB de memória | **15 ms e 9 MB** |
| Dispositivos com a política `AllSigned` ou o Modo de Linguagem Restrita | Não funcionava | Funciona |
| Onde fica o programa | `ProgramData`, onde um usuário comum podia interferir | `Program Files`, que só administradores podem alterar |
| Instalação | Script | MSI e `.intunewin`, com reparo, atualização e remoção limpa |
| O ponto foi mesmo criado? | Olhava uma vez, cedo demais, e podia criar um a cada 15 minutos | Espera até o Windows mostrar o ponto |

Os dois foram medidos no mesmo dispositivo, com o Windows 11 25H2. A página [Por que Rust](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Por-que-Rust) tem a comparação com C# e C++, e o que a escolha custa.

## Documentação

| Página | |
| --- | --- |
| [Implantação no Intune passo a passo](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Implantacao-no-Intune-Passo-a-Passo) | Políticas, perfil, aplicativo e piloto, clique a clique |
| [Referência das políticas](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Referencia-das-Politicas) | Cada configuração, valor e nome no registro |
| [Conferindo um dispositivo](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Conferindo-um-Dispositivo) | Status, resultados, log e eventos |
| [Solução de problemas](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Solucao-de-Problemas) | Sintomas, causas e correções |
| [Linha de comando](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Linha-de-Comando) | Comandos, códigos de saída e JSON |
| [Atualização e desinstalação](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Atualizacao-e-Desinstalacao) | Da 1.0, para versões mais novas, e remoção |
| [Modelo de segurança](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Modelo-de-Seguranca) | Permissões, conferência de arquivos e limites |

## Requisitos e limites

- Windows 10 versão 1809 ou posterior, ou Windows 11, em x64 ou ARM64. O Windows Server não tem Restauração do Sistema.
- Um ponto de restauração **não é um backup**: ele cobre arquivos do sistema, drivers, programas e o registro, não os documentos do usuário.
- Comece com um grupo piloto. As [limitações conhecidas](https://github.com/sesantanajr/Intune-RestorePointManager/wiki/Limitacoes-Conhecidas) dizem o que foi testado, e onde.

## Contribuições e licença

Problemas e ideias: [issues](https://github.com/sesantanajr/Intune-RestorePointManager/issues). Para compilar e testar o código, veja o [CONTRIBUTING](CONTRIBUTING.md). Para informar um problema de segurança, veja o [SECURITY](SECURITY.md). Você pode escrever em português.

[MIT](LICENSE) · Sérgio Sant'Ana Júnior · Feito para a comunidade [Jornada 365](https://jornada365.cloud). Sem vínculo com a Microsoft.
