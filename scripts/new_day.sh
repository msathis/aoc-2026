#!/usr/bin/env bash
# Scaffold a new day module from the day01 template.
# Usage: scripts/new_day.sh <n>      (n = 1..25)
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "usage: $0 <day 1-25>" >&2
  exit 2
fi

n="$1"
if ! [[ "$n" =~ ^[0-9]+$ ]] || (( 10#$n < 1 || 10#$n > 25 )); then
  echo "error: day must be a number between 1 and 25, got '$n'" >&2
  exit 2
fi

num=$((10#$n))
pad=$(printf '%02d' "$num")

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
template="$root/src/days/day01.rs"
target="$root/src/days/day${pad}.rs"
mod_file="$root/src/days/mod.rs"

if [[ -e "$target" ]]; then
  echo "error: $target already exists" >&2
  exit 1
fi
if grep -qx "pub mod day${pad};" "$mod_file"; then
  echo "error: 'pub mod day${pad};' already present in $mod_file" >&2
  exit 1
fi

sed -e "s/day01/day${pad}/g" \
    -e "s/Day 01/Day ${pad}/g" \
    -e "s/read_example(1)/read_example(${num})/g" \
    "$template" > "$target"

# Ensure mod.rs ends with a newline before appending.
if [[ -s "$mod_file" && -n "$(tail -c1 "$mod_file")" ]]; then
  printf '\n' >> "$mod_file"
fi
echo "pub mod day${pad};" >> "$mod_file"

echo "Created $target"
echo "Added 'pub mod day${pad};' to $mod_file"
echo
echo "Next: add a match arm in src/main.rs solvers():"
echo "    ${num} => Some((day${pad}::part1, day${pad}::part2)),"
echo
echo "Also add the example to inputs/examples/day${pad}.txt and the real input to inputs/day${pad}.txt."
