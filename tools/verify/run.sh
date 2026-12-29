#!/usr/bin/env bash
# Formats all SQL of a trinodb/trino checkout and checks the result with Trino's parser.
# usage: tools/verify/run.sh path/to/trino
set -euo pipefail
trino=$(realpath "$1")
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

mvn -q dependency:build-classpath -Dmdep.outputFile="$tmp/cp"
cp="$tmp:$(cat "$tmp/cp")"
javac -cp "$cp" -d "$tmp" Verify.java
cargo build -q --release -p renkov-core --example batch
batch=../../target/release/examples/batch

python3 extract.py "$trino" > "$tmp/candidates"
java -cp "$cp" Verify filter "$tmp/candidates" "$tmp/0"
# The same statements with comments in random places.
for seed in 1 2 3; do python3 mutate.py "$tmp/0" $seed > "$tmp/$seed"; done

# All options that are on by default turned off, and the other way round.
off="add-as=false indent-functions=false standard-operators=false break-all-then=false break-closing-then=true break-operators=false"
for name in select from where case lists with subqueries values conditions when parentheses alias return merge set columns properties \
  table-functions functions; do
  off="$off break-$name=false"
done
other="break-group-by=true break-on=true break-arguments=true break-subqueries=false break-then=true then-style=trailing on-style=leading"

status=0
for input in 0 1 2 3; do
  for options in "" "line-width=40 comma-style=leading" "keyword-case=lower indent-width=2" "$off" "$other"; do
    # shellcheck disable=SC2086
    $batch "$tmp/$input" "$tmp/out" type-case=preserve function-case=preserve full-type-names=false \
      add-semicolon=false $options
    java -cp "$cp" Verify compare "$tmp/$input" "$tmp/out" || status=1
  done
  $batch "$tmp/$input" "$tmp/out" add-semicolon=false
  java -cp "$cp" Verify compare-types "$tmp/$input" "$tmp/out" || status=1
done
exit $status
