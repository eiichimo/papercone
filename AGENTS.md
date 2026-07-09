# AGENTS Guide

This repository is a Windows-focused Rust audio CLI. Keep changes small, test the
workspace, and avoid treating live audio behavior as verified unless it was
checked on an actual Windows audio route.

## First Files To Read
1. `README.md`
2. `docs/playbook.md`
3. `docs/dev-workflow.md`
4. `docs/github-workflow.md`
5. Relevant crate files under `crates/`

## Project Shape
- `papercone-dsp`: pure DSP, presets, filters, saturation, compressor, limiter.
- `papercone-host`: CPAL device listing, stream setup, realtime buffering.
- `papercone-cli`: argument parsing, process lifetime, and user-facing CLI.

## Development Rules
- Prefer `./scripts/start-branch.sh <branch-name>` for new branches.
- If `develop` exists, use it as the integration branch. Until then, branch from
  `main` and use PRs back to `main`.
- Do not direct-push to protected branches once branch protection is enabled.
- Keep public text free of local absolute paths, usernames, machine names,
  secrets, and raw local-only logs.
- Use repo-relative paths in docs and PR bodies.

## Test Policy
- For code changes, run `cargo test --workspace` when a Rust toolchain is
  available.
- For release-oriented changes, also run `cargo build --workspace` and smoke
  `papercone --help`.
- For docs-only changes, tests may be skipped if the PR explains why.
- Manual Windows audio checks should start at low volume and should state the
  selected input/output route.

## Audio Safety
- Papercone processes live device streams. Avoid adding examples that encourage
  high output volume.
- Device routing should assume a virtual cable input and a real playback output.
- If changing stream setup or DSP gain staging, update troubleshooting or
  verification notes when behavior changes.
