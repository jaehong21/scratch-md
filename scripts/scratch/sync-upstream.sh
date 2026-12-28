#!/bin/bash
# Fetch and inspect by default. --start prepares a local merge for review.
set -euo pipefail
cd "$(dirname "$0")/../.."
case "${1:-}" in
  ""|--start) ;;
  *) echo 'usage: scripts/scratch/sync-upstream.sh [--start [upstream-main-sha]]' >&2; exit 2 ;;
esac
[[ $# -le 2 ]] || exit 2
verify_remote() {
  case "$(git remote get-url "$1")" in
    "https://github.com/$2"|"https://github.com/$2.git"|"git@github.com:$2.git"|"git@github.com:$2") ;;
    *) echo "Expected $1 to fetch github.com/$2. See docs/scratch/UPSTREAM.md." >&2; exit 1 ;;
  esac
}
verify_remote origin jaehong21/scratch-md
verify_remote upstream s1dashu/quiet-md
for remote in origin upstream; do
  git fetch --no-tags "$remote" "refs/heads/main:refs/remotes/$remote/main"
done
base=$(git rev-parse origin/main)
target=$(git rev-parse upstream/main)
if [[ $# == 2 ]]; then
  [[ "$2" =~ ^[0-9a-f]{7,40}$ ]] || { echo "Expected a commit SHA" >&2; exit 2; }
  target=$(git rev-parse --verify "$2^{commit}")
  git merge-base --is-ancestor "$target" upstream/main || { echo "Outside upstream/main" >&2; exit 1; }
fi
common=$(git merge-base "$base" "$target")
echo "origin/main $base"
echo "Quiet       $target"
echo "Last common $common"
marker=scripts/scratch/quiet-main.txt
recorded=$(git show "$base:$marker") || { echo "Missing Quiet history marker on origin/main." >&2; exit 1; }
if [[ ! "$recorded" =~ ^[0-9a-f]{40}$ ]] || ! git merge-base --is-ancestor "$recorded" "$base" || ! git merge-base --is-ancestor "$recorded" upstream/main; then
  echo "Invalid Quiet ancestry ($recorded). Check for a squashed sync or rewritten upstream before merging again." >&2
  exit 1
fi
if [[ "$common" == "$target" ]]; then echo "Already integrated."; exit 0; fi
echo "$(git rev-list --count "$base..$target") incoming commits"
git diff --shortstat "$common" "$target"
git log --format='%h %s' -n 8 "$base..$target" | cut -c1-110
if [[ $# == 0 ]]; then
  # merge-tree uses a temporary index and leaves the worktree and branches alone.
  git merge-tree --write-tree --name-only "$base" "$target" | sed '1d'
  echo "Clean trial merge. Review upstream CI before --start."
  exit 0
fi
[[ -z "$(git status --porcelain)" ]] || { echo "Commit or stash changes before --start" >&2; exit 1; }
if git show-ref --verify --quiet refs/heads/main && [[ "$(git rev-parse main)" != "$base" ]]; then
  echo "Reconcile local main with origin/main before --start." >&2; exit 1
fi
branch="sync/quiet-$(date +%F)-${target:0:8}"
git switch -c "$branch" --no-track "$base"
result=0
git merge --no-ff --no-commit "$target" || result=$?
if [[ "$(git rev-parse -q --verify MERGE_HEAD)" == "$target" ]] && git diff --quiet HEAD -- "$marker"; then
  echo "$target" > "$marker"
  git add -- "$marker"
else
  echo "Check MERGE_HEAD and the Quiet history marker before continuing." >&2
  exit 1
fi
if [[ $result != 0 ]]; then
  git diff --name-only --diff-filter=U
  echo "Merge stopped. See docs/scratch/UPSTREAM.md." >&2
  exit 1
fi
echo "Review the staged merge, run scripts/scratch/check.sh and follow docs/scratch/UPSTREAM.md."
