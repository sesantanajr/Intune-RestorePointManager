[English](Building-from-Source) · **Português (Brasil)**

# Compilando o código

## O repositório

| Pasta | Conteúdo |
| --- | --- |
| `src/` | O motor, em Rust. Os arquivos direto em `src/` são a lógica, e `src/win/` é tudo que conversa com o Windows. |
| `policies/` | ADMX, ADML em inglês e português e a pasta `extras`, que é gerada |
| `installer/` | Definição do MSI, para o WiX Toolset 5 |
| `scripts/` | Scripts de instalação, detecção e desinstalação para o Intune |
| `tests/` | Testes das políticas e o teste de instalação, que executa em dispositivos reais |
| `tools/` | Pacotes, políticas extras, diagramas, verificação de links e wiki |
| `wiki/`, `docs/` | Esta wiki e as imagens dela |

## Compilar e testar

Você precisa do Windows, do [Rust](https://rustup.rs) e da carga de trabalho *Desenvolvimento para desktop com C++* das [Ferramentas de Build do Visual Studio](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022), com as ferramentas para ARM64 se também for compilar para ARM. O `rustup` baixa sozinho a versão certa do Rust.

```powershell
cargo test
cargo clippy --all-targets -- --deny warnings
cargo build --release
```

O programa é `target\release\RestorePointManager.exe`. `status`, `diagnose` e `--help` funcionam sem instalar nada.

## Pacotes

Você também precisa do [PowerShell 7](https://learn.microsoft.com/powershell/scripting/install/installing-powershell-on-windows) e do [SDK do .NET](https://dotnet.microsoft.com/download), que baixa o WiX.

```powershell
rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc
New-Item out\bin\x64, out\bin\arm64 -ItemType Directory -Force
Copy-Item target\x86_64-pc-windows-msvc\release\RestorePointManager.exe out\bin\x64
Copy-Item target\aarch64-pc-windows-msvc\release\RestorePointManager.exe out\bin\arm64
.\tools\build-packages.ps1
```

A pasta `out` fica com os mesmos arquivos de um release.

### Assinar com o seu certificado

Assine os dois programas em `out\bin` antes de executar o `build-packages.ps1`, para que o programa assinado entre nos pacotes:

```powershell
signtool sign /fd SHA256 /tr <servidor de carimbo de data/hora> /td SHA256 /sha1 <impressão digital> out\bin\x64\RestorePointManager.exe out\bin\arm64\RestorePointManager.exe
```

O projeto não testa isto, porque não tem um certificado.

## Teste de instalação

O `tests\Installer.E2E.ps1` instala os pacotes, cria e apaga pontos, quebra coisas de propósito, atualiza e desinstala. **Ele altera o dispositivo: execute só em uma máquina virtual que você possa jogar fora.** O GitHub Actions o executa a cada mudança, no Windows 11 e no Windows Server.

## Políticas

- Os arquivos em `policies/extras` são gerados a partir dos principais: `python tools/build-policies.py`.
- O `cargo test` confere se o ADMX e o programa têm os mesmos valores e limites, se os dois idiomas estão completos e se nada da versão 1.0 sumiu.

## Documentação

```powershell
python tools/check_links.py      # arquivos, imagens, páginas da wiki e títulos
python tools/diagrams.py         # diagramas, em SVG
node tools/render-images.mjs     # de SVG para PNG, com o Chrome ou o Edge
bash tools/publish-wiki.sh       # mostra o que mudaria na wiki; --push publica
```

A wiki é editada na pasta `wiki`, nos dois idiomas, e depois publicada. Mudanças feitas direto no GitHub se perdem.

## Release

1. Mude a versão no `Cargo.toml` e descreva-a no `CHANGELOG.md`.
2. Envie a tag `v<versão>`.

O GitHub Actions compila tudo, executa todos os testes, assina os [atestados](Modelo-de-Seguranca#confira-se-um-arquivo-é-autêntico) e cria o release. Se um teste falhar, não há release.
