# Development Workflow

## Quick Start
```bash
./scripts/start-branch.sh chore/1-adopt-playbook
cargo test --workspace
```

Use an issue number in branch names when an issue exists. `no-issue` is allowed
only for private bootstrap work.

```bash
./scripts/start-branch.sh docs/no-issue-update-readme
```

## Branch Rules
- Branch names use one of these forms:
  - `feature/<issue>-<short-description>`
  - `fix/<issue>-<short-description>`
  - `refactor/<issue>-<short-description>`
  - `docs/<issue>-<short-description>`
  - `chore/<issue>-<short-description>`
  - `release/<yyyymmdd>-<topic>`
- `<issue>` should be a GitHub issue number. Use `no-issue` only for bootstrap
  or local-only maintenance.
- `./scripts/start-branch.sh` uses `develop` if present, otherwise `main`.
- Keep branch commands sequential. Do not run branch switching, pulling, or
  rebasing in parallel.

## Work Loop
1. Create or identify the issue.
2. Start a branch with `./scripts/start-branch.sh`.
3. Make the smallest coherent change.
4. Run checks appropriate to the change.
5. Update docs when behavior, setup, or operational rules change.
6. Open a PR with `Summary`, `Changes`, `Testing`, and `Related Issues`.

## Sync Rules
- Avoid plain `git pull`.
- For the base branch, use `git pull --ff-only origin <base>`.
- For an existing work branch, use `git fetch origin` followed by
  `git rebase origin/<base>` when rebasing is appropriate.

## Checks
Run the smallest set that proves the change.

| Change type | Expected checks |
|---|---|
| DSP logic | `cargo test --workspace` |
| CLI parsing | `cargo test --workspace`, `cargo run -p papercone-cli -- --help` |
| Host/audio stream setup | `cargo test --workspace`, manual Windows device check |
| Docs only | No Rust test required; explain in PR `Testing` |
| Release | `cargo build --release --workspace`, `papercone --help`, manual route smoke |

Manual route smoke means:

1. Run `papercone --list-devices`.
2. Select a virtual audio cable or routed capture device as `--input`.
3. Select a real playback device as `--output`.
4. Start with low system and output volume.
5. Use `--preset effect-check` when confirming the wet path is audible.

## Documentation Hygiene
- Use repo-relative paths.
- Do not write local absolute paths, usernames, machine names, API keys, tokens,
  secrets, or raw local-only logs into docs, issues, or PR text.
- Avoid time-limited phrasing when a stable rule can be stated instead.
- If a note depends on a machine or device, describe the class of environment
  rather than the individual local setup.

## PR Body
Use these sections:

```md
## Summary

## Changes

## Testing

## Related Issues
- Refs #
```

For normal development PRs, use `Refs #<issue>`. Reserve `Fixes` or `Closes`
for release PRs or tasks that should close immediately on merge.

## Release Checklist
- Build a release binary.
- Smoke `papercone --help`.
- Verify `papercone --list-devices` on Windows.
- Verify one virtual-input to real-output route at low volume.
- Record the preset, input type, output type, and observed result in the PR.
- Note any known device/sample-rate limitation.
