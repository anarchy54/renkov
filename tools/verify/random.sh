#!/usr/bin/env bash
# Formats random SQL with random options and checks the result:
#   - Trino's parser gives the same syntax tree, also for both sides of `{% if %}`
#   - formatting twice changes nothing
#   - the result looks right (shape.py)
#   - nearly everything that Trino accepts is formatted
# usage: tools/verify/random.sh [SEED]...   (each seed takes some seconds; default: 1 2 3)
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
[ $# -gt 0 ] || set -- 1 2 3

if [ -z "${BATCH:-}" ]; then
  cargo build -q --release -p renkov-core --example batch
  BATCH=../../target/release/examples/batch
fi
mvn -q -B dependency:build-classpath -Dmdep.outputFile="$tmp/cp"
cp="$tmp:$(cat "$tmp/cp")"
javac -cp "$cp" -d "$tmp" Verify.java Generate.java

status=0
fail() {
  echo "FAILED: $1"
  status=1
}

# Formats $1 as $tmp/out with the options behind $2, the share of statements in percent that
# may be refused. Those are not changed, so this is only to notice when there are more.
format() {
  local in=$1 refused=$2
  shift 2
  "$BATCH" "$in" "$tmp/out" add-semicolon=false "$@" > "$tmp/log"
  tail -n 1 "$tmp/log"
  grep -q ' 0 not stable$' "$tmp/log" || { grep -m 1 -A 60 '^UNSTABLE' "$tmp/log"; fail "not stable"; }
  tail -n 1 "$tmp/log" | awk -v max="$refused" '{ exit !($3 * 100 > $1 * max) }' \
    && { grep -m 5 -A 3 '^REFUSED' "$tmp/log"; fail "too many statements refused"; }
  return 0
}

# Compares the syntax trees of $1 and $2.
compare() {
  java -cp "$cp" Verify compare-types "$1" "$2" > "$tmp/trees" || { head -n 60 "$tmp/trees"; fail "different meaning"; }
  tail -n 1 "$tmp/trees"
}

shape() {
  python3 shape.py "$1" "$tmp/out" "$tmp/log" ${2:-} > "$tmp/shape" || { head -n 80 "$tmp/shape"; fail "wrong shape"; }
  tail -n 1 "$tmp/shape"
}

for seed in "$@"; do
  other=$(python3 options.py "$seed")
  echo "== seed $seed, options: $other"

  echo "- statements"
  java -cp "$cp" Generate "$seed" 6000 "$tmp/plain"
  format "$tmp/plain" 0.55
  compare "$tmp/plain" "$tmp/out"
  shape "$tmp/plain" plain
  python3 directives.py "$seed" < "$tmp/out" > "$tmp/directives"
  # shellcheck disable=SC2086
  format "$tmp/plain" 0.55 $other
  compare "$tmp/plain" "$tmp/out"
  shape "$tmp/plain"

  echo "- with comments"
  python3 mutate.py "$tmp/plain" "$seed" > "$tmp/comments"
  # shellcheck disable=SC2086
  for options in "" "$other"; do
    format "$tmp/comments" 0.55 $options
    compare "$tmp/comments" "$tmp/out"
    shape "$tmp/comments"
  done

  echo "- with directives"
  # shellcheck disable=SC2086
  for options in "" "$other"; do
    # `ignore-start` also covers what is behind the statement.
    format "$tmp/directives" 10 $options
    compare "$tmp/directives" "$tmp/out"
  done

  echo "- with templates"
  python3 templates.py branches "$seed" > "$tmp/branches"
  python3 templates.py anywhere "$seed" > "$tmp/anywhere"
  # shellcheck disable=SC2086
  for options in "" "comma-style=leading" "$other"; do
    # `where {% if x %} a {% else %} b {% endif %}` and two others are no SQL as they stand.
    format "$tmp/branches" 13 $options
    shape "$tmp/branches"
    for value in true false; do
      python3 templates.py render $value < "$tmp/branches" > "$tmp/before"
      python3 templates.py render $value < "$tmp/out" > "$tmp/after"
      compare "$tmp/before" "$tmp/after"
    done
    format "$tmp/anywhere" 0 $options
    shape "$tmp/anywhere"
  done
done
exit $status
