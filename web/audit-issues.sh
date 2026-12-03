#!/usr/bin/env bash
# One issue per npm advisory that audit.sh refused, and the open `GHSA-` issues
# whose advisory is gone closed: what `actions-rust-lang/audit` does for Rust.
# Run by the `npm` job of `.github/workflows/audit.yml`, on `main` only, after
# audit.sh wrote the file that AUDIT_REFUSED_TSV names.

set -euo pipefail

tsv=${AUDIT_REFUSED_TSV:-}
if [ -z "$tsv" ] || [ ! -f "$tsv" ]; then
  echo "❌ no list of refused advisories (AUDIT_REFUSED_TSV='$tsv'): audit.sh did not finish, no issue opened or closed" >&2
  exit 1
fi

open=$(gh issue list --state open --limit 1000 --json number,title |
  jq -r '.[] | select(.title | startswith("GHSA-")) | [.number, .title] | @tsv')

already_open() { # <GHSA>
  local number title
  while IFS=$'\t' read -r number title; do
    [[ $title == "$1"* ]] && return 0
  done <<<"$open"
  return 1
}

# ⚠️ Each `gh` in these loops reads /dev/null, so none can consume the loop's input.
refused_ids=()
while IFS=$'\t' read -r severity id package title; do
  [ -n "$id" ] || continue
  refused_ids+=("$id")
  if already_open "$id"; then
    echo "already open: $id"
    continue
  fi
  gh issue create --title "$id: $title" --body "**Severity:** $severity
**Package:** \`$package\`, a runtime dependency of the dashboard
**Advisory:** https://github.com/advisories/$id

Upgrade the package, or accept the advisory in \`web/audit-exceptions.json\` with its reason and when to revisit it." </dev/null
  echo "opened: $id"
done <"$tsv"

while IFS=$'\t' read -r number title; do
  [ -n "$number" ] || continue
  for id in "${refused_ids[@]}"; do
    [[ $title == "$id"* ]] && continue 2
  done
  gh issue close "$number" </dev/null
  echo "closed: #$number $title"
done <<<"$open"
