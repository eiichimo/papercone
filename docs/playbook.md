# Papercone Playbook Adoption

Papercone adopts the reusable engineering rules from `engineering-playbook` with
Rust- and audio-specific adjustments.

## Source
- Source repository: `engineering-playbook`
- Adopted source commit: `235f01cb8bf1935883da0bb27cd51b96317b747d`
- Adoption style: selective copy and adaptation, not blind template overwrite

## Adopted
- Branch naming and branch-start helper.
- PR body sections: `Summary`, `Changes`, `Testing`, and related issues.
- Public text sanitization rules for docs, issues, PRs, and release notes.
- GitHub label categories for status, type, priority, and area.
- Issue and PR templates.
- Docs-only test skip policy.
- Windows realtime audio troubleshooting structure.

## Adapted For Papercone
- The repository currently has only `main`, so branch tooling falls back to
  `main` when `develop` is not present.
- Rust checks replace language placeholders from the shared template.
- Area labels are specific to this project: CLI, DSP, audio host, routing,
  docs, and CI.
- Release verification includes a CLI smoke check and manual Windows audio route
  checks.
- Troubleshooting focuses on CPAL device enumeration, sample-rate compatibility,
  access denied errors, and dry/wet routing mistakes.

## Update Procedure
1. Review the latest `engineering-playbook` changes.
2. Decide whether each change applies to this Rust CLI project.
3. Update the local docs or templates.
4. Update the adopted source commit above.
5. Run the relevant checks from `docs/dev-workflow.md`.

## Returned To Playbook Working Tree
- Added a Rust overlay.
- Updated template application so `docs/github-labels.md` and
  `scripts/create-github-labels.sh` are copied with the rest of the common
  workflow files.

## Remaining Candidate Upstream Improvements
- Add a branch-start helper that supports repositories before `develop` exists.
- Add a Windows realtime audio checklist tailored to CPAL/WASAPI device routing.
