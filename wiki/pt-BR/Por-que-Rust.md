[English](Why-Rust) · **Português (Brasil)**

# Por que Rust

A versão 1.0 era um script PowerShell. Para a versão 2.0, a pergunta era se valia melhorá-lo ou escrever um programa nativo, e em qual linguagem. Esta página registra a decisão e no que ela se baseia.

## O que havia de errado com o script

Alguns problemas podiam ser corrigidos no PowerShell. Estes não, ou só pela metade:

| Problema | Por quê |
| --- | --- |
| Não executa onde o PowerShell é restrito | Com a política `AllSigned` ou o Modo de Linguagem Restrita, que muitas organizações usam, o motor e as chamadas dele ao Windows eram bloqueados |
| Parece um malware | Um script escondido que executa como SYSTEM a cada 15 minutos, compila código e chama o `vssadmin` é também o que muitos ataques fazem |
| Custa caro para o que faz | Cada verificação iniciava o PowerShell e o .NET só para descobrir que não havia nada a fazer, 96 vezes por dia |
| Não tem uma instalação de verdade | Sem um MSI não há versão, reparo nem remoção limpa. Foi também assim que surgiu o [problema de segurança da 1.0](Modelo-de-Seguranca#versão-10). |

## Os números

Uma verificação em que não há nada a fazer, que é o que acontece quase sempre. Mediana, no mesmo dispositivo:

| | Versão 1.0 (PowerShell) | Versão 2.0 (Rust) |
| --- | --- | --- |
| Tempo | 762 ms | **15 ms** |
| Tempo de processador | 875 ms | **16 ms**, o mínimo que o Windows mede |
| Memória, no máximo | 118 MB | **9 MB** |

Medido pelos [testes automáticos](https://github.com/sesantanajr/Intune-RestorePointManager/actions/workflows/ci.yml), no Windows 11 Enterprise 25H2 com processador ARM. Os números dos seus dispositivos serão outros, mas a diferença é dessa ordem. O programa é um único arquivo de cerca de meio megabyte, e o MSI tem cerca de 700 KB.

## As opções

| | PowerShell | C# (.NET) | Rust | C++ |
| --- | --- | --- | --- | --- |
| Precisa de algo no dispositivo | Do PowerShell, liberado por política | Do antigo .NET Framework, ou de 60 MB ou mais de runtime para cada programa | De nada | De nada |
| Acesso à API do Windows | Pelo .NET ou por código compilado na hora | Bom | Bom, com as [bibliotecas da Microsoft](https://github.com/microsoft/windows-rs) | O melhor |
| Erros de memória, em um programa que executa como SYSTEM | Não | Não | Não, exceto nas chamadas ao Windows, que são marcadas | Possíveis |
| x64 e ARM64 com o mesmo código-fonte | Sim | Sim | Sim | Sim |
| Testes da lógica sem o Windows | Difíceis | Fáceis | Fáceis | Possíveis |

O Rust foi escolhido porque o resultado é um único arquivo pequeno, que não precisa de nada, inicia na hora e é seguro por padrão. O C# com compilação nativa foi a alternativa mais próxima.

## O que isso custa

- **O programa não é assinado.** Scripts têm o mesmo problema, mas um programa sem assinatura chama mais a atenção do App Control e do Defender. O [modelo de segurança](Modelo-de-Seguranca#o-programa-não-é-assinado) diz o que fazer.
- **Um administrador não consegue lê-lo no dispositivo**, como faria com um script. Em troca, o código-fonte é público e cada arquivo tem uma [prova de onde foi gerado](Modelo-de-Seguranca#confira-se-um-arquivo-é-autêntico).
- **Menos gente que administra Windows conhece Rust do que PowerShell.** Por isso a lógica fica separada das chamadas ao Windows, e o código explica por que faz o que faz.

## O que não mudou

As políticas, os nomes e os valores delas no registro. Um perfil da versão 1.0 funciona na versão 2.0 sem mudanças. Os scripts para o Intune continuam em PowerShell, porque é o que o Intune executa, mas eles só instalam, detectam e removem.
