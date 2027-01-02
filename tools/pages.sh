#!/usr/bin/env bash
# Puts the web page and the DBeaver plugin on the branch gh-pages, which GitHub Pages
# shows at https://anarchy54.github.io/renkov/. The release job in ci.yml runs it.
#
#   index.html                          the web page
#   p2.index, *.xml, plugins, features  for DBeaver: the address is set in users' DBeaver, so they stay here
#
# usage: tools/pages.sh renkov.html renkov-dbeaver.zip "commit message"
set -euo pipefail
site=$(mktemp -d)
trap 'rm -rf "$site" "$site.index"' EXIT

cp "$1" "$site/index.html"
unzip -q "$2" -d "$site"
cp "$(dirname "$0")/../dbeaver/site/p2.index" "$site"
touch "$site/.nojekyll"
chmod -R u=rwX,go=rX "$site"

parent=()
if git fetch -q origin gh-pages 2> /dev/null; then parent=(-p "$(git rev-parse FETCH_HEAD)"); fi
export GIT_INDEX_FILE=$site.index
git --work-tree="$site" add -Af "$site"
commit=$(git commit-tree "$(git write-tree)" "${parent[@]}" -m "$3")
git push -q origin "$commit:refs/heads/gh-pages"
echo "gh-pages: $commit"
