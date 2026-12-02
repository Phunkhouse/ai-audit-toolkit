#!/usr/bin/env bash
# Build the GitHub Pages site into an output folder (default: _site).
# The site is static: this copies site/ and checks that every local file
# index.html references exists, including the sample report the viewer loads.
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
repo_dir="$(cd -- "$script_dir/.." && pwd -P)"
out="${1:-$repo_dir/_site}"

case "$out" in
  ''|/|"$repo_dir"|"$repo_dir/") printf 'Refusing to build into %s\n' "$out" >&2; exit 2 ;;
esac

rm -rf -- "$out"
mkdir -p -- "$out"
cp -R "$repo_dir/site/." "$out/"
# GitHub Pages: serve files as they are, without Jekyll.
touch "$out/.nojekyll"

missing=0
while IFS= read -r ref; do
  case "$ref" in
    ''|http://*|https://*|mailto:*|data:*|//*|\#*) continue ;;
  esac
  ref="${ref%%#*}"
  if [[ ! -e "$out/$ref" ]]; then
    printf 'Missing site file %s referenced from index.html\n' "$ref" >&2
    missing=1
  fi
done < <(grep -oE '(href|src)="[^"]*"' "$out/index.html" | sed -E 's/^(href|src)="//; s/"$//')
while IFS= read -r ref; do
  if [[ ! -e "$out/$ref" ]]; then
    printf 'Missing sample file %s loaded by viewer.js\n' "$ref" >&2
    missing=1
  fi
done < <(grep -oE "'samples/[^']+'" "$out/viewer.js" | tr -d "'")
[[ "$missing" -eq 0 ]] || exit 1

printf 'Built site into %s\n' "$out"
