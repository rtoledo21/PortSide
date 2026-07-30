#!/usr/bin/env bash
#
# tag-milestone.sh
#
# Automates PortSide's git tagging conventions (PM-Standards.md), so sprint
# and scope-baseline tags always use the exact message format instead of
# being retyped by hand each time. Prompts for confirmation before tagging
# and pushing, since a pushed tag is effectively public and permanent.
#
# Usage:
#   scripts/tag-milestone.sh sprint <N> <points> <goal-summary>
#   scripts/tag-milestone.sh baseline <story-count> <points>
#
# Examples:
#   scripts/tag-milestone.sh sprint 1 10 "core engine + CLI skeleton + captive portal check"
#   scripts/tag-milestone.sh baseline 19 75

set -euo pipefail

usage() {
  echo "Usage:"
  echo "  $0 sprint <N> <points> <goal-summary>"
  echo "  $0 baseline <story-count> <points>"
  exit 1
}

[ $# -ge 1 ] || usage

case "$1" in
  sprint)
    [ $# -eq 4 ] || usage
    n="$2"; points="$3"; goal="$4"
    tag="sprint-$(printf '%02d' "$n")"
    message="Sprint ${n} complete — ${points} pts accepted / ${goal}"
    ;;
  baseline)
    [ $# -eq 3 ] || usage
    stories="$2"; points="$3"
    tag="scope-baseline-v1"
    message="Initial scope baseline — ${stories} stories, ${points} pts"
    ;;
  *)
    usage
    ;;
esac

if git rev-parse "$tag" >/dev/null 2>&1; then
  echo "Tag '$tag' already exists locally — aborting rather than overwrite it."
  echo "If you actually need to move it, do that manually (git tag -f), it's not this script's job."
  exit 1
fi

echo "About to create tag: $tag"
echo "Message:             $message"
read -rp "Proceed? [y/N] " confirm
if [[ ! "$confirm" =~ ^[Yy]$ ]]; then
  echo "Aborted — nothing tagged."
  exit 1
fi

git tag -a "$tag" -m "$message"
git push origin "$tag"
echo "Tagged and pushed: $tag"
