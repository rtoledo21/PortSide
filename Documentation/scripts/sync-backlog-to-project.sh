#!/usr/bin/env bash
#
# sync-backlog-to-project.sh
#
# One-time backfill: creates a GitHub Issue for each PortSide backlog story
# and adds it to the GitHub Projects board (SprintBoardSetup.md), setting
# the Estimate, Iteration, and Status fields to match Backlog.md.
#
# This is NOT a repeating sync. Re-running it will re-add issues that are
# already in the project rather than update them cleanly — run it once for
# the initial backfill, then manage status/points changes by hand (or via
# `gh project item-edit`) as the sprint progresses.
#
# Prerequisites:
#   - `gh auth login` already run
#   - `jq` installed
#   - The project itself, and its Estimate/Iteration/Status fields, already
#     created per SprintBoardSetup.md (this script does not create fields)
#
# Before running: fill in PROJECT_NUMBER, PROJECT_ID, and the field/option/
# iteration IDs below. Get them via:
#   gh project list --owner "@me"
#   gh project field-list <PROJECT_NUMBER> --owner "@me" --format json | jq .

set -euo pipefail

REPO="rtoledo21/PortSide"
PROJECT_NUMBER=1                      # from `gh project list --owner "@me"`
PROJECT_ID="PVT_xxxxxxxx"             # from field-list output
ESTIMATE_FIELD_ID="PVTF_xxxxxxxx"
ITERATION_FIELD_ID="PVTIF_xxxxxxxx"
STATUS_FIELD_ID="PVTSSF_xxxxxxxx"

declare -A STATUS_OPTION=(
  [Todo]="xxxxxxxx" [InProgress]="xxxxxxxx" [InReview]="xxxxxxxx" [Done]="xxxxxxxx"
)
declare -A ITERATION_ID=(
  [1]="xxxxxxxx" [2]="xxxxxxxx" [3]="xxxxxxxx" [4]="xxxxxxxx"
)

# ID | Title | Points | Sprint (blank = cross-cutting) | Status
# Keep this in sync with Documentation/Backlog.md by hand — this table is a
# working copy for scripting purposes, Backlog.md remains the source of truth.
STORIES=(
"US-001|Core check engine & Check trait scaffolding|5|1|Done"
"US-002|CLI skeleton & argument parsing|2|1|Todo"
"US-003|Captive portal detection check|3|1|Todo"
"US-004|DNS resolver sanity check|3|2|Todo"
"US-005|TLS certificate pinning check|5|2|Todo"
"US-006|Human-readable colored output|3|2|Todo"
"US-007|JSON output mode|2|2|Todo"
"US-008|Per-network config file for known-good baselines|5|2|Todo"
"US-009|Platform abstraction layer (Linux+macOS)|8|3|Todo"
"US-010|Unit test fixtures for platform parsing|3|3|Todo"
"US-011|ARP spoofing detection check|5|3|Todo"
"US-012|VPN killswitch verification check|5|3|Todo"
"US-013|Home-lab validation environment|5|3|Todo"
"US-014|Bridged-adapter Linux VM on Windows host validation pass|3|3|Todo"
"US-015|Integration tests gated behind --ignored/feature flag|3|3|Todo"
"US-016|ratatui live dashboard (stretch)|8|4|Todo"
"US-017|Packaged builds for Linux and macOS (stretch)|3|4|Todo"
"US-018|README: install instructions + what this tool does not do|2||Todo"
"US-019|Zero-outbound-calls / no-telemetry verification audit|2||Todo"
)

for row in "${STORIES[@]}"; do
  IFS='|' read -r id title points sprint status <<< "$row"
  full_title="$id — $title"

  existing=$(gh issue list -R "$REPO" --search "\"$id\" in:title" --json title,url \
             --jq ".[] | select(.title == \"$full_title\") | .url")
  if [ -n "$existing" ]; then
    issue_url="$existing"
    echo "$id: issue already exists, reusing"
  else
    issue_url=$(gh issue create -R "$REPO" --title "$full_title" \
                 --body "Full Given/When/Then acceptance criteria: see Backlog.md.")
    echo "$id: created $issue_url"
  fi

  item_id=$(gh project item-add "$PROJECT_NUMBER" --owner "@me" --url "$issue_url" \
              --format json --jq '.id')

  gh project item-edit --id "$item_id" --project-id "$PROJECT_ID" \
     --field-id "$ESTIMATE_FIELD_ID" --number "$points"

  if [ -n "$sprint" ]; then
    gh project item-edit --id "$item_id" --project-id "$PROJECT_ID" \
       --field-id "$ITERATION_FIELD_ID" --iteration-id "${ITERATION_ID[$sprint]}"
  fi

  gh project item-edit --id "$item_id" --project-id "$PROJECT_ID" \
     --field-id "$STATUS_FIELD_ID" --single-select-option-id "${STATUS_OPTION[$status]}"
done

echo "Done. Verify the board: gh project view $PROJECT_NUMBER --owner \"@me\" --web"
