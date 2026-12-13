[English](Troubleshooting) · **Português (Brasil)**

# Solução de problemas

Comece por `LastResult` e `LastMessage` em [Conferindo um dispositivo](Conferindo-um-Dispositivo#3-estado).

| Sintoma | Causa provável | Correção |
| --- | --- | --- |
| Chave da política ausente | Perfil não atribuído ao dispositivo, ou ainda não sincronizado | Confira a atribuição (grupo de dispositivos); sincronize; veja o estado do perfil na página do dispositivo |
| `NotEnabled` | *Ativar pontos de restauração agendados* não está **Enabled** | Habilite no perfil |
| Tarefa ausente | Motor não instalado | Confira o status do script de plataforma no dispositivo; ou use Correções (*Remediations*) para autorreparo |
| `Failed`, mensagem cita `SystemProtectionOff` | Proteção do Sistema desligada na unidade do Windows | Habilite a [política de Proteção do Sistema](Referencia-das-Politicas#4-ativar-a-proteção-do-sistema-na-unidade-do-windows), ou ligue em *Propriedades do Sistema* |
| `Failed`, mensagem `SystemRestore.CreateRestorePoint returned <número>` (sem a dica SystemProtectionOff) | O Windows recusou: espaço das cópias de sombra pequeno, disco cheio ou problema no VSS | Aumente o *Uso máximo do disco*; libere espaço; confira se o serviço `VSS` não está desabilitado |
| `DisabledByWindowsPolicy` | Política `DisableSR` (Configuração do Computador > Modelos Administrativos > Sistema > Restauração do Sistema > *Desativar a Restauração do Sistema*) | Remova essa configuração de outros perfis/GPOs |
| Ponto em horário diferente do esperado | Fuso horário local, dispositivo desligado no horário, ou até 15 minutos de atraso | Esperado: veja [Frequência e agendamento](Frequencia-e-Agendamento#precisão) |
| Dois pontos no primeiro dia | Primeira verificação após a instalação mais o primeiro horário agendado | Esperado, uma vez |
| *A cada inicialização* não cria depois de desligar | Inicialização Rápida: desligar não é uma nova inicialização | Use *Reiniciar*, ou desligue a Inicialização Rápida por política própria |
| Nome com formato de data padrão | *Formato da data* ou *da hora* inválido | Veja o aviso no log e corrija o formato |
| Pontos antigos somem | O Windows apaga os mais antigos quando o espaço enche (de qualquer origem), ou a retenção removeu os da própria solução | Aumente o *Uso máximo do disco* ou a *Quantidade máxima de pontos* |
| Script de plataforma com *Failed* | Script rodou sem SYSTEM ou em 32 bits, ou a pasta está bloqueada | Confira as configurações do script (*logged on credentials: No*, *64 bit: Yes*); leia `Logs\Install.log` |
| Scripts bloqueados pela política de execução | GPO `AllSigned` (escopo `MachinePolicy`) | Assine os scripts com o seu certificado de assinatura de código |

## Coletar o que o suporte precisa

```powershell
$o = "$env:TEMP\rpm-diag"; New-Item $o -ItemType Directory -Force | Out-Null
Get-ItemProperty HKLM:\SOFTWARE\Policies\Jornada365\RestorePointManager | Out-File "$o\policy.txt"
Get-ItemProperty HKLM:\SOFTWARE\Jornada365\RestorePointManager\State | Out-File "$o\state.txt"
Get-ComputerRestorePoint | Out-File "$o\restore-points.txt"
vssadmin list shadowstorage | Out-File "$o\shadowstorage.txt"
Copy-Item "$env:ProgramData\Jornada365\RestorePointManager\Logs\*" $o
Compress-Archive "$o\*" "$env:TEMP\rpm-diag.zip" -Force
```

Revise os arquivos antes de compartilhar: eles contêm o nome do dispositivo.
