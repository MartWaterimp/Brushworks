#!/usr/bin/env bash
# Bump the build number that packaged builds report.
set -euo pipefail
cd "$(dirname "$0")/.."

current=$(tr -dc '0-9' < build-number.txt)
[ -n "$current" ] || current=0
next=$((current + 1))
printf '%s\n' "$next" > build-number.txt
echo "build $next"
