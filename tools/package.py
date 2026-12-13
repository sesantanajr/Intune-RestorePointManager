#!/usr/bin/env python3
"""Builds the release package (standard library only).

  python3 tools/package.py         write out/Intune-RestorePointManager.zip and out/SHA256SUMS.txt

The zip has a stable name so that the README download button can always point to
https://github.com/sesantanajr/Intune-RestorePointManager/releases/latest/download/Intune-RestorePointManager.zip
Inside, everything sits in a folder named with the version (Intune-RestorePointManager-<version>/).
"""
from __future__ import annotations

import hashlib
import re
import subprocess
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "out"
ZIP_NAME = "Intune-RestorePointManager.zip"
FILES = [
    "policies/RestorePointManager.admx",
    "policies/en-US/RestorePointManager.adml",
    "policies/pt-BR/RestorePointManager.adml",
    "policies/intune-pt-BR/RestorePointManager.adml",
    "scripts/Install-RestorePointManager.ps1",
    "scripts/Detect-RestorePointManager.ps1",
    "scripts/Uninstall-RestorePointManager.ps1",
    "README.md",
    "README.pt-BR.md",
    "CHANGELOG.md",
    "LICENSE",
]


def version() -> str:
    text = (ROOT / "src" / "RestorePointManager.ps1").read_text(encoding="utf-8-sig")
    match = re.search(r"\$script:RpmVersion\s*=\s*'([0-9.]+)'", text)
    if not match:
        raise SystemExit("Engine version not found in src/RestorePointManager.ps1")
    return match.group(1)


def main() -> int:
    subprocess.run([sys.executable, str(ROOT / "tools" / "build.py"), "--check"], check=True)
    ver = version()
    OUT.mkdir(exist_ok=True)
    target = OUT / ZIP_NAME
    folder = f"Intune-RestorePointManager-{ver}"
    with zipfile.ZipFile(target, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for rel in FILES:
            src = ROOT / rel
            info = zipfile.ZipInfo(f"{folder}/{rel}", date_time=(2026, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            zf.writestr(info, src.read_bytes())
    sums = [f"{hashlib.sha256(target.read_bytes()).hexdigest()}  {ZIP_NAME}"]
    for rel in FILES[:7]:
        sums.append(f"{hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()}  {folder}/{rel}")
    (OUT / "SHA256SUMS.txt").write_text("\n".join(sums) + "\n", encoding="ascii")
    print(f"version {ver}: {target.relative_to(ROOT)} ({target.stat().st_size} bytes), out/SHA256SUMS.txt")
    return 0


if __name__ == "__main__":
    sys.exit(main())
