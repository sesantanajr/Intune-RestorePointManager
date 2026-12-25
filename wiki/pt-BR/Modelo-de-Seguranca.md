[English](Security-Model) · **Português (Brasil)**

# Modelo de segurança

O motor executa como SYSTEM, porque o Windows só deixa administradores criarem pontos de restauração. Por isso a regra é: **nada que um usuário comum possa alterar tem efeito sobre ele**.

| O quê | Quem pode alterar | Como |
| --- | --- | --- |
| Programa, em `C:\Program Files` | Administradores e SYSTEM | Permissões de Arquivos de Programas |
| Política, em `HKLM\SOFTWARE\Policies` | Administradores, Intune e Política de Grupo | Permissões da chave |
| Estado, em `HKLM\SOFTWARE\Jornada365` | Administradores e SYSTEM | Permissões de `HKLM\SOFTWARE` |
| Log e arquivo de bloqueio, em `%SystemRoot%\Logs` | Administradores e SYSTEM. Os usuários podem ler o log. | Permissões da pasta do Windows |
| Tarefa agendada | Administradores e SYSTEM. Os usuários podem vê-la. | Permissões da tarefa |

- **Sem rede.** O programa não tem código de rede. Só o script `Install-RestorePointManager.ps1` baixa algo: o MSI da própria versão, cujo hash ele confere.
- **Sem outros programas.** Ele não inicia o PowerShell nem linhas de comando. Usa as interfaces do Windows diretamente e só carrega bibliotecas da pasta do Windows.
- **Entrada conferida.** Cada valor da política tem tipo, faixa e tamanho máximo. O que não serve é trocado pelo padrão. Caracteres de controle são removidos dos nomes.
- **Exclusão cuidadosa.** Ele só apaga [pontos que ele mesmo criou](Arquitetura#quais-pontos-são-dele).
- **Poucas dependências.** Além da biblioteca padrão do Rust, só as [bibliotecas do Windows feitas pela Microsoft](https://github.com/microsoft/windows-rs), em versões fixas.

## Confira se um arquivo é autêntico

O GitHub Actions gera os arquivos de cada release a partir do código-fonte público. Há duas formas de conferir se um arquivo é um deles.

**Hash.** Compare o resultado com o `SHA256SUMS.txt`, no [release](https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest):

```powershell
Get-FileHash .\RestorePointManager-x64.msi
```

**Atestado.** É mais forte, porque não depende da página do release. Ele prova qual código-fonte e qual fluxo de trabalho geraram o arquivo. Precisa do [GitHub CLI](https://cli.github.com):

```powershell
gh attestation verify .\RestorePointManager-x64.msi --repo sesantanajr/Intune-RestorePointManager
```

## O programa não é assinado

O programa e os instaladores não têm certificado de assinatura de código. O Intune os instala mesmo assim, mas algumas proteções tratam programas sem assinatura de outra forma:

| Se os seus dispositivos têm | O que acontece | O que fazer |
| --- | --- | --- |
| **App Control for Business** | Bloqueia o programa, a menos que uma regra o permita | Torne a Intune Management Extension um [instalador gerenciado](https://learn.microsoft.com/intune/device-configuration/endpoint-security/manage-app-control) e ligue *Trust apps from managed installers* antes de distribuir o aplicativo |
| **AppLocker** | As regras padrão permitem Arquivos de Programas | Sem as regras padrão, permita o programa pelo hash ou pela pasta |
| **Regra de redução da superfície de ataque** *Block executable files from running unless they meet a prevalence, age, or trusted list criterion* | Pode bloquear um programa novo que poucos dispositivos têm | Adicione `%ProgramFiles%\Jornada365\RestorePointManager\RestorePointManager.exe` às [exclusões desta regra](https://learn.microsoft.com/defender-endpoint/attack-surface-reduction-rules-configure) |
| **SmartScreen** | Avisa quem baixa o MSI com um navegador e o abre | Não afeta o Intune |

Organizações que têm o próprio certificado podem [assinar o programa](Compilando-o-Codigo#assinar-com-o-seu-certificado).

## Versão 1.0

**Atualize todos os dispositivos que têm a versão 1.0.** Ela protegia a pasta `%ProgramData%\Jornada365\RestorePointManager`, mas não a pasta `Jornada365`, acima dela. Qualquer usuário pode criar pastas em `%ProgramData%`. Quem criasse a `Jornada365` antes da instalação seria o dono dela e poderia, depois, renomear a pasta protegida e pôr outra no lugar, com outro motor. Esse motor executaria como SYSTEM.

A versão 2.0 fica em Arquivos de Programas, onde isso não é possível. Ao ser instalada, ela remove a tarefa e a pasta da versão 1.0, sem seguir links que alguém possa ter deixado lá.

## Limites

- Um administrador do dispositivo pode parar a tarefa, apagar os pontos ou remover o programa. O aplicativo e a [Remediation](Opcoes-de-Instalacao-do-Motor#remediations-relatório-e-reparo) o instalam de novo.
- Pontos de restauração não protegem contra ransomware nem contra quem tem direitos de administrador, que pode apagá-los.
- Voltar para um ponto também pode desfazer atualizações de segurança. Deixe o Windows Update executar em seguida.

## Informe um problema de segurança

Veja o [SECURITY.md](https://github.com/sesantanajr/Intune-RestorePointManager/blob/main/SECURITY.md) (em inglês). Você pode escrever em português.
