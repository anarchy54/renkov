#!/usr/bin/env bash
# Puts the web page and the DBeaver plugin on the branch gh-pages, which GitHub Pages
# shows at https://anarchy54.github.io/renkov/. The release job in ci.yml runs it.
#
#   index.html                          the web page
#   dbeaver/                            how to install the plugin
#   p2.index, *.xml, plugins, features  for DBeaver: the address is set in users' DBeaver, so they stay here
#   web/                                the first address of the web page
#
# usage: tools/pages.sh renkov.html renkov-dbeaver.zip "commit message"
set -euo pipefail
site=$(mktemp -d)
trap 'rm -rf "$site" "$site.index"' EXIT

cp "$1" "$site/index.html"
unzip -q "$2" -d "$site"
source=$(dirname "$0")/../dbeaver/site
cp "$source/p2.index" "$site"
mkdir "$site/dbeaver" "$site/web"
cp "$source/index.html" "$source/icon.png" "$site/dbeaver"
cat > "$site/web/index.html" <<'HTML'
<!DOCTYPE html>
<html lang="ko">
<meta charset="utf-8">
<meta http-equiv="refresh" content="0; url=../">
<title>renkov: Trino SQL 포맷터</title>
<p><a href="../">renkov: Trino SQL 포맷터</a>로 이동합니다.</p>
</html>
HTML
touch "$site/.nojekyll"
chmod -R u=rwX,go=rX "$site"

parent=()
if git fetch -q origin gh-pages 2> /dev/null; then parent=(-p "$(git rev-parse FETCH_HEAD)"); fi
export GIT_INDEX_FILE=$site.index
git --work-tree="$site" add -Af "$site"
commit=$(git commit-tree "$(git write-tree)" "${parent[@]}" -m "$3")
git push -q origin "$commit:refs/heads/gh-pages"
echo "gh-pages: $commit"
