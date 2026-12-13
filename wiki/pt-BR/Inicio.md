[English](Home) · **Português (Brasil)**

![Intune Restore Point Manager](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/assets/branding/hero-banner.png)

# Intune Restore Point Manager

O Intune Restore Point Manager cria **pontos de restauração do Windows de forma agendada** em dispositivos gerenciados pelo Microsoft Intune (ou por GPO). Tudo é configurado por uma **política ADMX/ADML**: o nome do ponto com data e hora, a frequência, a Proteção do Sistema, a retenção e as condições. Nenhum software de terceiros é instalado: uma tarefa agendada nativa do Windows executa o Windows PowerShell nativo e chama a API nativa da Restauração do Sistema.

A versão atual é a 1.0.0 (veja o [changelog](https://github.com/sesantanajr/Intune-RestorePointManager/blob/main/CHANGELOG.md)). Licença MIT, criado para a comunidade [Jornada 365](https://jornada365.cloud). Sem vínculo com a Microsoft.

## O que você ganha

| Recurso | Detalhes |
| --- | --- |
| Nome com data e hora | Modelo como `Intune - {DATA} {HORA}` com os formatos de data e hora que você quiser → `Intune - 12/12/2026 12:00` |
| Frequência | A cada N horas, diária, semanal, mensal ou a cada inicialização, com recuperação quando o dispositivo estava desligado |
| Proteção do Sistema | Liga na unidade do Windows e define o limite de espaço em disco (opcional) |
| Retenção | Mantém os últimos N pontos criados pela solução; nunca apaga os criados pelo Windows |
| Condições | Espera a tomada em notebooks; pula quando já existe um ponto recente |
| Relatórios | Estado no registro, arquivo de log, eventos no log Aplicativo, saída da detecção nas Correções |

## Comece por aqui

1. [Requisitos](Requisitos): o que os dispositivos e o tenant precisam.
2. [**Implantação no Intune passo a passo**](Implantacao-no-Intune-Passo-a-Passo): importar o ADMX, criar o perfil, instalar o motor. Cada passo tem print.
3. [Referência das políticas](Referencia-das-Politicas): o que cada configuração faz, seus valores e o valor no registro.
4. [Conferindo um dispositivo](Conferindo-um-Dispositivo): como provar que funciona em um dispositivo piloto.

## Como funciona, em uma imagem

![Arquitetura](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/architecture-pt.png)

O perfil grava a política em `HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager`. Uma tarefa agendada executa o motor como SYSTEM cinco minutos após a inicialização e a cada 15 minutos. O motor lê a política, decide se há um ponto devido e o cria com o nome resolvido. Veja [Arquitetura](Arquitetura).

## Segurança em um minuto

* Sem a política habilitada, o motor não faz nada (`NotEnabled`).
* Nunca remove pontos criados pelo Windows, por instaladores ou por outras ferramentas: a retenção só mexe nos que ele mesmo criou.
* Respeita a política do Windows que desliga a Restauração do Sistema (`DisableSR`).
* O limite de 24 horas do Windows entre pontos é liberado só durante a chamada do próprio motor e restaurado logo depois.
* Sem acesso à rede, sem downloads, sem serviço residente: um script, uma tarefa agendada, uma chave de registro.
* Ponto de restauração não é backup. Cobre arquivos de sistema, drivers, programas e o registro, não os documentos do usuário.
