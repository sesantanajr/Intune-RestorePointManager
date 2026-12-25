[English](Home) · **Português (Brasil)**

![Restore Point Manager](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/assets/branding/hero-banner.png)

# Intune Restore Point Manager

O Restore Point Manager cria **pontos de restauração do Windows de forma agendada**, nos dispositivos que você gerencia com o Microsoft Intune ou com a Diretiva de Grupo. Quando um driver, uma atualização ou uma configuração quebra um dispositivo, existe um ponto recente para onde voltar.

Você decide tudo por **políticas ADMX**: o nome, o agendamento, quanto disco usar, quantos pontos manter e quando não criar. Um pequeno programa nativo em cada dispositivo lê as políticas e faz o trabalho.

## Comece aqui

1. [Requisitos](Requisitos): o que os dispositivos e o tenant precisam ter.
2. [**Implantação no Intune passo a passo**](Implantacao-no-Intune-Passo-a-Passo): políticas, perfil, aplicativo e piloto, clique a clique.
3. [Referência das políticas](Referencia-das-Politicas): o que cada configuração faz.
4. [Conferindo um dispositivo](Conferindo-um-Dispositivo): como saber que funciona.

Já usa a versão 1.0? Seus perfis continuam funcionando. Veja [como atualizar](Atualizacao-e-Desinstalacao#a-partir-da-versão-10).

## Downloads

| Arquivo | Para quê |
| --- | --- |
| **[RestorePointManager-x64.intunewin](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-x64.intunewin)** | Aplicativo Win32 do Intune, para dispositivos Intel e AMD |
| **[RestorePointManager-arm64.intunewin](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-arm64.intunewin)** | Aplicativo Win32 do Intune, para dispositivos ARM |
| [RestorePointManager-x64.msi](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-x64.msi) · [RestorePointManager-arm64.msi](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/RestorePointManager-arm64.msi) | Outras ferramentas de distribuição, ou um único dispositivo |
| [Intune-RestorePointManager.zip](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip) | Tudo: instaladores, políticas ADMX e ADML e scripts |

Os outros arquivos, os hashes e as notas da versão estão no [último release](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest).

## Como funciona

![O perfil do Intune grava a política no registro, o aplicativo Win32 instala uma tarefa agendada, a tarefa executa o motor e o motor chama a Restauração do Sistema](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/architecture-pt.png)

Uma tarefa agendada executa o motor 5 minutos depois que o Windows inicia e a cada 15 minutos. O motor lê a política, cria um ponto de restauração se estiver na hora e termina. A página de [arquitetura](Arquitetura) explica cada parte.

## O que você pode esperar

- Nada acontece até que a política *Ativar pontos de restauração agendados* esteja habilitada.
- Ele só apaga pontos que ele mesmo criou. Os do Windows Update, de instaladores e de outros programas nunca são tocados.
- Ele respeita a política do Windows que desliga a Restauração do Sistema.
- Ele não usa a rede e não envia nada a lugar nenhum.
- Quando algo falha, o dispositivo diz por quê, e o [`diagnose`](Linha-de-Comando#diagnose) diz como corrigir.

> Um ponto de restauração **não é um backup**. Ele cobre arquivos do sistema, drivers, programas e o registro, não os documentos do usuário.
