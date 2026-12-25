#!/usr/bin/env python3
"""Checks the links of the README files and of the wiki, without using the network.

  python3 tools/check_links.py

Links to a file, to an image, to a wiki page and to a heading must exist, also when they are written as full addresses of
this repository. Links to a file of the release must have the name of a file that tools/build-packages.ps1 makes. Every
wiki page must have a translation, and be in the sidebar.
"""
import re
import sys
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parent.parent
WIKI = ROOT / "wiki"
REPOSITORY = "https://github.com/sesantanajr/Intune-RestorePointManager"
RAW = "https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/"
RELEASE_FILES = {
    "Install-RestorePointManager.ps1", "Intune-RestorePointManager.zip", "SHA256SUMS.txt",
    *(f"RestorePointManager-{arch}.{kind}" for arch in ("x64", "arm64") for kind in ("msi", "intunewin")),
}
# [text](target), ![text](target), <a href="target"> and <img src="target">
LINK = re.compile(r"\]\(<?([^)\s>]+)>?(?:\s+\"[^\"]*\")?\)|(?:href|src)=\"([^\"]+)\"")


def without_code(text):
    return re.sub(r"`[^`\n]*`", "", re.sub(r"^(```|~~~).*?^\1", "", text, flags=re.S | re.M))


def anchors(path):
    """The anchors that GitHub gives to the headings of a page."""
    text = re.sub(r"^(```|~~~).*?^\1", "", path.read_text(encoding="utf-8"), flags=re.S | re.M)
    found = set()
    for title in re.findall(r"^#{1,6}\s+(.+?)\s*$", text, re.M):
        title = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", title)
        name = re.sub(r"[^\w\- ]", "", title.lower()).replace(" ", "-")
        number = 0
        while (candidate := f"{name}-{number}" if number else name) in found:
            number += 1
        found.add(candidate)
    return found


def problem(source, target, pages):
    """What is wrong with a link, or None."""
    address, _, anchor = target.partition("#")
    if address.startswith(REPOSITORY + "/wiki"):
        name = address[len(REPOSITORY + "/wiki"):].strip("/") or "Home"
        path = pages.get(unquote(name))
    elif address.startswith(f"{REPOSITORY}/releases/latest/download/"):
        return None if address.rsplit("/", 1)[1] in RELEASE_FILES else "the release has no such file"
    elif match := re.match(re.escape(REPOSITORY) + r"/(?:blob|tree)/main/(.+)", address):
        path = ROOT / unquote(match[1])
    elif address.startswith(RAW):
        path = ROOT / unquote(address[len(RAW):])
    elif re.match(r"[a-z]+:", address):
        return None
    elif not address:
        path = source
    elif WIKI in source.parents:
        path = pages.get(unquote(address))
    else:
        path = source.parent / unquote(address)
    if path is None or not path.exists():
        return "not found"
    if anchor and path.suffix == ".md" and unquote(anchor) not in anchors(path):
        return "the page has no such heading"
    return None


def main():
    pages = {path.stem: path for path in WIKI.glob("*/*.md")}
    files = [*ROOT.glob("*.md"), *ROOT.glob(".github/**/*.md"), *WIKI.rglob("*.md")]
    problems, links = [], 0
    for file in files:
        for match in LINK.finditer(without_code(file.read_text(encoding="utf-8"))):
            links += 1
            target = match[1] or match[2]
            if reason := problem(file, target, pages):
                problems.append(f"{file.relative_to(ROOT).as_posix()}: {target}: {reason}")

    sidebar = (WIKI / "_Sidebar.md").read_text(encoding="utf-8")
    problems += [f"wiki/_Sidebar.md: the page {name} is missing" for name in pages if f"]({name})" not in sidebar]
    # The first line of a page has the link to its translation, and the translation links back.
    for name, path in pages.items():
        first = path.read_text(encoding="utf-8").split("\n", 1)[0]
        other = next((pages[link] for link in re.findall(r"\]\(([\w-]+)\)", first) if link in pages), None)
        if other is None or other.parent == path.parent or f"]({name})" not in other.read_text(encoding="utf-8").split("\n", 1)[0]:
            problems.append(f"{path.relative_to(ROOT).as_posix()}: the first line does not lead to a translation and back")

    print("\n".join(problems) or f"{links} links in {len(files)} files are fine.")
    return 1 if problems else 0


sys.exit(main())
