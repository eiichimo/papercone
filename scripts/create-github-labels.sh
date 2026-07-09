#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'EOT'
Usage: ./scripts/create-github-labels.sh [--repo owner/repo]
EOT
}

repo=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --repo)
      if [[ $# -lt 2 ]]; then
        echo "ERROR: --repo requires owner/repo" >&2
        exit 1
      fi
      repo="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "ERROR: unknown argument: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

repo_args=()
if [[ -n "$repo" ]]; then
  repo_args=(--repo "$repo")
fi

create_label() {
  local name="$1"
  local color="$2"
  local description="$3"
  gh label create "$name" \
    --color "$color" \
    --description "$description" \
    --force \
    "${repo_args[@]}"
}

create_label "status: backlog" "6B7280" "Ready to be prioritized; no active work has started."
create_label "status: in progress" "2563EB" "Implementation or investigation is actively underway."
create_label "status: in develop" "7C3AED" "Merged into develop but not yet released from main."
create_label "status: released" "059669" "Included in a release from main."

create_label "type: feature" "0F766E" "New capability, enhancement, or user-visible improvement."
create_label "type: bug" "DC2626" "Defect, regression, or behavior that is incorrect."
create_label "type: chore" "4B5563" "Maintenance, tooling, workflow, or non-feature work."

create_label "priority: high" "B91C1C" "Important and time-sensitive."
create_label "priority: medium" "D97706" "Normal scheduling priority."
create_label "priority: low" "65A30D" "Useful but not urgent."

create_label "area: cli" "0284C7" "Command-line entry points, arguments, and console output."
create_label "area: dsp" "7C2D12" "DSP chain, presets, filters, saturation, compression, or limiter behavior."
create_label "area: audio-host" "9333EA" "CPAL host integration, device enumeration, streams, or buffering."
create_label "area: routing" "DB2777" "Windows routing, virtual cables, device setup, or user audio path."
create_label "area: docs" "475569" "Documentation, workflow notes, or runbooks."
create_label "area: ci" "16A34A" "GitHub Actions, checks, release automation, or scripts."
