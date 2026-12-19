#!/usr/bin/env bash
# Reads changed paths, one per line, and prints "false" when all of them are text that no Rust
# build or test reads. Prints "true" otherwise, also for an empty list.
set -euo pipefail

seen=false
while IFS= read -r path; do
  seen=true
  case $path in
    docs/* | specs/* | .claude/* | .specify/*) ;;
    */*) echo true; exit 0 ;;
    *.md) ;;
    *) echo true; exit 0 ;;
  esac
done

if [ "$seen" = true ]; then echo false; else echo true; fi
