**English** · [Português (Brasil)](Compilando-o-Codigo)

# Building from source

```text
policies/        ADMX and ADMLs (en-US, pt-BR; intune-pt-BR is generated)
src/             engine and script templates (edit here)
scripts/         generated install/detect scripts + hand-written uninstall
tests/           Python (ADMX/ADML) and Pester (engine, end-to-end) tests
tools/           build.py, diagrams.py, check_links.py, publish-wiki.sh
wiki/            this wiki (en-US, pt-BR)
```

## Build

```bash
python3 tools/build.py          # embeds src/RestorePointManager.ps1 into scripts/*.ps1, copies the pt-BR ADML
python3 tools/build.py --check  # fails if scripts/ is out of date
```

The build requires the engine to be ASCII only and refuses an engine line that starts with `'@`, because it is embedded in a single-quoted here-string. Generated scripts are written with a UTF-8 BOM and CRLF line endings.

## Tests

```bash
python3 -m unittest discover -s tests -v        # ADMX/ADML structure and consistency
```

```powershell
Invoke-Pester tests/RestorePointManager.Tests.ps1    # engine logic (any Windows)
Invoke-Pester tests/Install.E2E.Tests.ps1            # install/detect/uninstall as admin (changes the machine)
```

The CI (`.github/workflows/ci.yml`) runs the static checks on Ubuntu and PSScriptAnalyzer, the Pester unit tests and the end-to-end tests on Windows.

## Documentation assets

```bash
python3 tools/package.py            # out/Intune-RestorePointManager.zip + SHA256SUMS.txt (release asset)
python3 tools/diagrams.py --png     # docs/images/diagrams (needs cairosvg for PNG)
python3 tools/check_links.py        # relative links in READMEs, docs and wiki
bash tools/publish-wiki.sh          # dry run; add --push to publish the wiki
```
