"""Checks relative links in README files, docs/ and wiki/ (standard library only).

Repository Markdown: [text](path/file.md#anchor) must point to an existing file.
Wiki pages (wiki/<lang>/*.md): GitHub wiki links without extension, [text](Page-Name), must match a page in the same language
folder (or another language folder when the link starts with en-US/ or pt-BR/ in the published wiki name scheme).
External links (http, https, mailto) are not fetched.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LINK = re.compile(r"(?<!!)\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)|!\[[^\]]*\]\(([^)\s]+)\)")
CODE = re.compile(r"```.*?```", re.S)


def wiki_pages() -> set[str]:
    return {p.stem for p in (ROOT / "wiki").rglob("*.md")}


def check(file: Path, pages: set[str]) -> list[str]:
    text = CODE.sub("", file.read_text(encoding="utf-8"))
    errors = []
    in_wiki = (ROOT / "wiki") in file.parents
    for m in LINK.finditer(text):
        target = m.group(1) or m.group(2)
        if target.startswith(("http://", "https://", "mailto:", "#")):
            continue
        path = target.split("#", 1)[0]
        if not path:
            continue
        if in_wiki and "/" not in path and "." not in Path(path).name:
            if path not in pages:
                errors.append(f"{file.relative_to(ROOT)}: wiki page not found: {target}")
            continue
        resolved = (file.parent / path).resolve()
        if not resolved.exists():
            errors.append(f"{file.relative_to(ROOT)}: broken link: {target}")
    return errors


def main() -> int:
    files = [*ROOT.glob("*.md"), *(ROOT / "docs").rglob("*.md"), *(ROOT / "wiki").rglob("*.md"), *(ROOT / ".github").rglob("*.md")]
    pages = wiki_pages()
    errors = [e for f in files for e in check(f, pages)]
    for e in errors:
        print(e)
    print(f"{len(files)} Markdown files checked, {len(errors)} broken links.")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
