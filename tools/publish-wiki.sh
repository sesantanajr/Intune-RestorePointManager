#!/usr/bin/env bash
# Publishes the folder wiki/ to the GitHub wiki of this repository.
#
#   tools/publish-wiki.sh          shows what would change
#   tools/publish-wiki.sh --push   publishes it
#
# A GitHub wiki has no folders, so the pages of both languages are copied side by side: English pages have English names
# and Portuguese pages have Portuguese names. _Sidebar.md and _Footer.md are shared.
# It uses your own Git credentials. PYTHON is the Python to use (default: python3).
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
source="$root/wiki"
remote="https://github.com/sesantanajr/Intune-RestorePointManager.wiki.git"

case "${1-}" in
  --push|"") ;;
  *) sed -n '2,9p' "$0"; exit 2 ;;
esac

"${PYTHON:-python3}" "$root/tools/check_links.py"
repeated="$(cd "$source" && ls en-US pt-BR | grep '\.md$' | sort | uniq -d)"
if [ -n "$repeated" ]; then
  echo "The same page name in both languages: $repeated" >&2
  exit 1
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
git clone --quiet "$remote" "$work"
find "$work" -maxdepth 1 -name '*.md' -delete
cp "$source"/en-US/*.md "$source"/pt-BR/*.md "$source"/_*.md "$work"
git -C "$work" add --all
if git -C "$work" diff --cached --quiet; then
  echo "The wiki is up to date."
  exit
fi
git -C "$work" diff --cached --stat

if [ "${1-}" != --push ]; then
  echo "Nothing was published. Use --push to publish."
  exit
fi
git -C "$work" \
  -c user.name="$(git -C "$root" config user.name)" \
  -c user.email="$(git -C "$root" config user.email)" \
  commit --quiet --message "Update from $(git -C "$root" rev-parse --short HEAD)"
git -C "$work" push --quiet origin HEAD
echo "Published: https://github.com/sesantanajr/Intune-RestorePointManager/wiki"
