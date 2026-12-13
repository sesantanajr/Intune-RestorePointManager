[English](Building-from-Source) · **Português (Brasil)**

# Compilando o código

```text
policies/        ADMX e ADMLs (en-US, pt-BR; intune-pt-BR é gerado)
src/             motor e modelos dos scripts (edite aqui)
scripts/         scripts de instalação/detecção gerados + desinstalação escrita à mão
tests/           testes Python (ADMX/ADML) e Pester (motor, ponta a ponta)
tools/           build.py, diagrams.py, check_links.py, publish-wiki.sh
wiki/            esta wiki (en-US, pt-BR)
```

## Build

```bash
python3 tools/build.py          # embute src/RestorePointManager.ps1 em scripts/*.ps1 e copia o ADML pt-BR
python3 tools/build.py --check  # falha se scripts/ estiver desatualizado
```

O build exige o motor só em ASCII e recusa uma linha do motor que comece com `'@`, porque ele é embutido em uma here-string entre aspas simples. Os scripts gerados são gravados em UTF-8 com BOM e finais de linha CRLF.

## Testes

```bash
python3 -m unittest discover -s tests -v        # estrutura e consistência do ADMX/ADML
```

```powershell
Invoke-Pester tests/RestorePointManager.Tests.ps1    # lógica do motor (qualquer Windows)
Invoke-Pester tests/Install.E2E.Tests.ps1            # instalar/detectar/desinstalar como admin (altera a máquina)
```

O CI (`.github/workflows/ci.yml`) roda as verificações estáticas no Ubuntu e o PSScriptAnalyzer, os testes unitários Pester e os de ponta a ponta no Windows.

## Imagens da documentação

```bash
python3 tools/package.py            # out/Intune-RestorePointManager.zip + SHA256SUMS.txt (arquivo da release)
python3 tools/diagrams.py --png     # docs/images/diagrams (precisa do cairosvg para PNG)
python3 tools/check_links.py        # links relativos nos READMEs, docs e wiki
bash tools/publish-wiki.sh          # simulação; adicione --push para publicar a wiki
```
