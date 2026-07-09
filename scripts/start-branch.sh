#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'EOT'
Usage: ./scripts/start-branch.sh <branch-name>

Allowed branch patterns:
  feature/<issue-number>-<short-description>
  fix/<issue-number>-<short-description>
  refactor/<issue-number>-<short-description>
  docs/<issue-number>-<short-description>
  chore/<issue-number>-<short-description>
  release/<yyyymmdd>-<topic>

Bootstrap-only branch names may use no-issue:
  docs/no-issue-update-readme
EOT
}

if [[ $# -ne 1 ]]; then
  usage >&2
  exit 1
fi

branch_name="$1"
work_pattern='^(feature|fix|refactor|docs|chore)/([0-9]+|no-issue)-[a-z0-9][a-z0-9-]*$'
release_pattern='^release/[0-9]{8}-[a-z0-9][a-z0-9-]*$'

if [[ ! "$branch_name" =~ $work_pattern && ! "$branch_name" =~ $release_pattern ]]; then
  echo "ERROR: invalid branch name: $branch_name" >&2
  usage >&2
  exit 1
fi

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "ERROR: this command must be run inside a git repository." >&2
  exit 1
fi

if [[ -n "$(git status --porcelain)" ]]; then
  echo "ERROR: working tree is dirty. Commit/stash changes before creating/switching branch." >&2
  exit 1
fi

base_branch="${PAPERCONE_BASE_BRANCH:-}"
if [[ -z "$base_branch" ]]; then
  if git show-ref --verify --quiet refs/heads/develop; then
    base_branch="develop"
  elif git ls-remote --exit-code --heads origin develop >/dev/null 2>&1; then
    base_branch="develop"
  else
    base_branch="main"
  fi
fi

echo "[1/4] switch to base branch: $base_branch"
if git show-ref --verify --quiet "refs/heads/$base_branch"; then
  git switch "$base_branch"
else
  git switch -c "$base_branch" --track "origin/$base_branch"
fi

echo "[2/4] update base branch"
git pull --ff-only origin "$base_branch"

if git show-ref --verify --quiet "refs/heads/$branch_name"; then
  echo "[3/4] switch existing local branch: $branch_name"
  git switch "$branch_name"
elif git ls-remote --exit-code --heads origin "$branch_name" >/dev/null 2>&1; then
  echo "[3/4] switch existing remote branch: $branch_name"
  git switch -c "$branch_name" --track "origin/$branch_name"
else
  echo "[3/4] create new branch: $branch_name"
  git switch -c "$branch_name"
fi

echo "[4/4] verify state"
echo "base: $base_branch"
echo "branch: $(git branch --show-current)"
echo "HEAD: $(git rev-parse HEAD)"
echo "origin/$base_branch: $(git rev-parse "origin/$base_branch")"
git status --short --branch
