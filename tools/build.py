#!/usr/bin/env python3
"""Builds the deployable scripts from src/ and the Intune pt-BR ADML variant.

  python3 tools/build.py          write scripts/ and policies/intune-pt-BR/
  python3 tools/build.py --check  fail if any generated file is out of date (used by CI)

Outputs:
  scripts/Install-RestorePointManager.ps1  installer with the engine embedded (one file for Intune)
  scripts/Detect-RestorePointManager.ps1   Remediations detection script (expected engine hash)
  policies/intune-pt-BR/RestorePointManager.adml  copy of the pt-BR ADML to upload to Intune, whose
                                                  ADMX import only accepts one (en-US slot) ADML
"""
from __future__ import annotations

import hashlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "src"
ENGINE = SRC / "RestorePointManager.ps1"
BOM = b"\xef\xbb\xbf"


def read_text(path: Path) -> str:
    raw = path.read_bytes()
    if raw.startswith(BOM):
        raw = raw[len(BOM):]
    return raw.decode("utf-8").replace("\r\n", "\n")


def to_crlf_bytes(text: str, bom: bool) -> bytes:
    data = text.replace("\r\n", "\n").replace("\n", "\r\n").encode("utf-8")
    return (BOM + data) if bom else data


def engine_canonical(engine: str) -> bytes:
    """Bytes the installer writes on the device: BOM + CRLF text + final CRLF (see the install template)."""
    return BOM + (engine.rstrip("\n").replace("\n", "\r\n") + "\r\n").encode("utf-8")


def build() -> dict[Path, bytes]:
    engine = read_text(ENGINE).rstrip("\n")
    for path in [ENGINE, *SRC.glob("*.template.ps1"), ROOT / "scripts" / "Uninstall-RestorePointManager.ps1"]:
        text = read_text(path)
        bad = [i + 1 for i, line in enumerate(text.split("\n")) if any(ord(c) > 127 for c in line)]
        if bad:
            sys.exit(f"{path.relative_to(ROOT)}: non-ASCII characters on lines {bad[:10]} (Windows PowerShell 5.1)")
    if any(line.startswith("'@") for line in engine.split("\n")):
        sys.exit("src/RestorePointManager.ps1: a line starts with '@ and would end the installer here-string")

    match = re.search(r"^\$script:RpmVersion\s*=\s*'([0-9]+\.[0-9]+\.[0-9]+)'", engine, re.M)
    if not match:
        sys.exit("src/RestorePointManager.ps1: $script:RpmVersion not found")
    version = match.group(1)
    sha = hashlib.sha256(engine_canonical(engine)).hexdigest()

    out: dict[Path, bytes] = {}
    for name in ("Install-RestorePointManager", "Detect-RestorePointManager"):
        text = read_text(SRC / f"{name}.template.ps1")
        text = text.replace("__VERSION__", version).replace("__ENGINE_SHA256__", sha)
        if "__ENGINE__" in text:
            text = text.replace("__ENGINE__", engine)
        leftover = re.findall(r"__[A-Z0-9_]+__", text)
        if leftover:
            sys.exit(f"{name}: unreplaced tokens {leftover}")
        out[ROOT / "scripts" / f"{name}.ps1"] = to_crlf_bytes(text, bom=True)

    adml = (ROOT / "policies" / "pt-BR" / "RestorePointManager.adml").read_bytes()
    out[ROOT / "policies" / "intune-pt-BR" / "RestorePointManager.adml"] = adml
    return out


def main() -> int:
    check = "--check" in sys.argv[1:]
    stale = []
    for path, data in build().items():
        if check:
            if not path.exists() or path.read_bytes() != data:
                stale.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
            print(f"wrote {path.relative_to(ROOT)}")
    if stale:
        print("Out of date (run python3 tools/build.py):", *stale, sep="\n  ")
        return 1
    if check:
        print("Generated files are up to date.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
