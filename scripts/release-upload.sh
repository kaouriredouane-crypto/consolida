#!/usr/bin/env bash
# Adds one file to a GitHub Release, retrying with growing pauses: GitHub answers
# bursts of uploads with HTTP 403 "secondary rate limit". Usage: release-upload.sh <tag> <file>
set -euo pipefail
tag="$1"; file="$2"
for attempt in 1 2 3 4 5 6; do
  if gh release upload "$tag" "$file" --clobber; then
    sleep 2
    exit 0
  fi
  pause=$((attempt * 30))
  echo "Envoi de $file refusé (tentative $attempt), nouvel essai dans ${pause} s."
  sleep "$pause"
done
echo "::error::Impossible d'ajouter $file à la Release $tag."
exit 1
