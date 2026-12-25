[English](Troubleshooting) · **Português (Brasil)**

# Solução de problemas

Comece por aqui, em um PowerShell elevado no dispositivo:

```powershell
& "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe" diagnose
```

Ele confere o Windows, a política, a tarefa agendada, os serviços, a Proteção do Sistema e o disco. Para cada problema, diz como corrigir.

## Nenhum ponto de restauração

| O que você vê | Causa | Solução |
| --- | --- | --- |
| O programa não existe | O aplicativo não foi instalado | [O aplicativo não está instalado](#o-aplicativo-não-está-instalado) |
| `NotEnabled` | O perfil não chegou, ou *Ativar pontos de restauração agendados* não está habilitada | Confira a atribuição, sincronize o dispositivo e espere 15 minutos |
| `Failed`, e a mensagem cita `SystemProtectionOff` | A Proteção do Sistema está desligada na unidade do Windows | Habilite [Ativar a Proteção do Sistema na unidade do Windows](Referencia-das-Politicas#ativar-a-proteção-do-sistema-na-unidade-do-windows) |
| `Failed`, com um erro de `SRSetRestorePointW` | O disco está cheio, o espaço dos pontos é pequeno demais, ou um serviço de Cópias de Sombra de Volume está com problema | Libere espaço, aumente o *Uso máximo do disco* e procure erros das origens `VSS` e `volsnap` nos logs de eventos |
| `DisabledByWindowsPolicy` | Outro perfil ou GPO habilita *Desativar a Restauração do Sistema* | Deixe como *Não configurado*: **Modelos Administrativos** > **Sistema** > **Restauração do Sistema** |
| `WaitingForACPower` | O dispositivo está na bateria | Ligue na tomada, ou mude as [condições](Referencia-das-Politicas#condições-para-criar-pontos-de-restauração) |
| `WaitingForDiskSpace` | A unidade tem menos do que o [espaço livre mínimo](Referencia-das-Politicas#espaço-livre-mínimo-na-unidade-do-windows) | Libere espaço, ou diminua o mínimo. Diminuir a quantidade ou o uso de disco máximos dos pontos também libera espaço, na próxima verificação |
| `SkippedRecentRestorePoint` | Há um ponto dos últimos minutos que você configurou | Nada: o dispositivo já tem um |

Depois de uma falha, o motor espera antes de tentar de novo: 15 minutos, depois 30, até chegar a 6 horas. Para tentar na hora, execute `RestorePointManager.exe create`.

## O aplicativo não está instalado

| O que você vê | Causa | Solução |
| --- | --- | --- |
| O Intune não mostra status do aplicativo | A Intune Management Extension ainda não verificou | Espere até uma hora, ou reinicie o serviço dela no dispositivo |
| *Not applicable* | Arquitetura errada, ou Windows antigo | Dispositivos ARM precisam do aplicativo ARM64. O Windows precisa ser 1809 ou posterior. |
| Erro `0x87D1041C` (instalado, mas não detectado) | A regra de detecção não confere | Compare com o [passo a passo](Implantacao-no-Intune-Passo-a-Passo#parte-3-adicionar-o-aplicativo). O engano mais comum é *Yes* em *Associated with a 32-bit app*. |
| Erro 1603 (`0x80070643`) | Uma etapa da instalação falhou | Procure `error` no log do Windows Installer: execute `msiexec /i RestorePointManager-x64.msi /qn /l*v C:\Windows\Temp\rpm.log` em um prompt elevado |
| Erro 1625 (`0x80070659`) | Uma política do dispositivo proíbe a instalação | Confira as políticas do Windows Installer e do App Control |
| Erro 1633 (`0x80070661`), ou 1603 em um dispositivo com processador ARM | O MSI é do outro tipo de processador | Use o outro |
| Instalado, mas o programa nunca executa | O App Control, o AppLocker ou uma regra de redução da superfície de ataque o bloqueia, porque ele não é assinado | [O programa não é assinado](Modelo-de-Seguranca#o-programa-não-é-assinado) |

O log da Intune Management Extension é `C:\ProgramData\Microsoft\IntuneManagementExtension\Logs\IntuneManagementExtension.log`, e o dos aplicativos é `AppWorkload.log`, na mesma pasta.

## Algo parece errado

| O que você vê | Explicação |
| --- | --- |
| Dois pontos no primeiro dia | O primeiro é criado logo depois da instalação, e o segundo no horário agendado |
| Um ponto a cada 15 minutos | O dispositivo ainda tem a versão 1.0, que pode não perceber o que cria em versões recentes do Windows. [Atualize](Atualizacao-e-Desinstalacao#a-partir-da-versão-10). |
| Pontos em outro horário | O dispositivo estava desligado ou em suspensão, ou esperou uma condição. Os horários são locais em cada dispositivo. |
| Todos os dispositivos criam pontos no mesmo minuto | [Distribua os pontos em um período](Referencia-das-Politicas#distribuir-os-pontos-de-restauração-em-um-período) |
| O nome está com outro formato de data | O formato na política é inválido. O `status` mostra um aviso. |
| Mais pontos do que a quantidade máxima | Os limites só contam os que o Restore Point Manager criou. Eles também esperam cerca de 10 horas de uso depois que uma instalação nova encontra pontos mais antigos, ou que alguém volta para um. Veja [quais pontos são dele](Arquitetura#quais-pontos-são-dele). |
| Pontos antigos somem | O Windows apaga os mais antigos quando o espaço enche. Uma atualização de recursos do Windows normalmente apaga todos. |
| O Windows não volta para um ponto antigo | O Windows 11 versão 24H2 e posteriores só aceitam pontos que [passam em verificações de segurança](https://learn.microsoft.com/windows/win32/sr/restoring-the-system), e podem recusar os que têm mais de 60 dias |
| Um ponto sob demanda não apareceu | O identificador já foi usado. Digite um novo. |
| O evento 1007 volta todo dia | Um script da versão 1.0 ainda está atribuído e a instala de novo. [Remova a atribuição](Atualizacao-e-Desinstalacao#a-partir-da-versão-10). |
| A tarefa executa por vários minutos | Ela espera o horário exato do próximo ponto |

## Antes de abrir uma issue

Isto junta tudo que é útil em um arquivo:

```powershell
$rpm = "$env:ProgramFiles\Jornada365\RestorePointManager\RestorePointManager.exe"
$folder = New-Item "$env:TEMP\rpm-$(Get-Date -Format yyyyMMdd-HHmmss)" -ItemType Directory
[Console]::OutputEncoding = [Text.Encoding]::UTF8
foreach ($command in 'status', 'diagnose', 'list') { & $rpm $command | Out-File "$folder\$command.txt" -Encoding utf8 }
Copy-Item "$env:SystemRoot\Logs\RestorePointManager\*.log*" $folder
Get-ItemProperty HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager -ErrorAction Ignore | Out-File "$folder\policy.txt" -Encoding utf8
Compress-Archive "$folder\*" "$folder.zip"
"$folder.zip"
```

Olhe os arquivos antes de compartilhar. Eles podem ter o nome do dispositivo e os nomes dos seus pontos.

[Abrir uma issue](https://github.com/sesantanajr/Intune-RestorePointManager/issues/new/choose)
