#!/usr/bin/env bash
# Publishes wiki/ to the GitHub wiki of this repository.
#
# GitHub wikis are flat: wiki/en-US/*.md and wiki/pt-BR/*.md are copied side by side, so page names must be unique across
# languages (English pages use English names, Portuguese pages use Portuguese names). wiki/_Sidebar.md and wiki/_Footer.md are
# shared. Home.md is the English home page; Inicio.md is the Portuguese one.
#
# Default is a dry run that only builds the flat folder and prints the changes. Nothing is pushed without --push.
# The wiki must be initialized once in the GitHub UI (create any first page) before the wiki git repository exists.
#
# Usage: tools/publish-wiki.sh [--push] [--repo owner/name]
set -euo pipefail

repo="sesantanajr/Intune-RestorePointManager"
push=0
while [ $# -gt 0 ]; do
  case "$1" in
    --push) push=1 ;;
    --repo) repo="$2"; shift ;;
    -h|--help) sed -n '2,12p' "$0"; exit 0 ;;
    *) echo "Unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

root="$(cd "$(dirname "$0")/.." && pwd)"
src="$root/wiki"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# 1. Check that page names do not collide and links resolve before touching anything.
python3 "$root/tools/check_links.py" >/dev/null || { echo "Broken links: fix them first (python3 tools/check_links.py)." >&2; exit 1; }
dups="$(find "$src/en-US" "$src/pt-BR" -name '*.md' -printf '%f\n' | sort | uniq -d)"
if [ -n "$dups" ]; then echo "Duplicate page names across languages: $dups" >&2; exit 1; fi

# 2. Clone the wiki repository (HTTPS; uses your existing git credential helper, never a token on the command line).
git clone --quiet "https://github.com/$repo.wiki.git" "$work/wiki"
cd "$work/wiki"
find . -maxdepth 1 -name '*.md' -delete
cp "$src"/en-US/*.md "$src"/pt-BR/*.md .
cp "$src"/_Sidebar.md "$src"/_Footer.md .
git add -A
if git diff --cached --quiet; then echo "Wiki is already up to date."; exit 0; fi
git diff --cached --stat | tail -n 5

if [ "$push" -ne 1 ]; then
  echo "Dry run: nothing pushed. Run again with --push to publish."
  exit 0
fi
git -c user.name="$(git -C "$root" config user.name)" -c user.email="$(git -C "$root" config user.email)" \
  commit --quiet -m "Update wiki from $(git -C "$root" rev-parse --short HEAD)"
git push --quiet origin HEAD
echo "Wiki published: https://github.com/$repo/wiki"
