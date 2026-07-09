# GitHub Workflow

Papercone starts with a lightweight workflow because the repository currently
has only `main`. The shared playbook's `develop` model can be enabled when the
project needs a separate integration branch.

## Current Branch Model

| Branch | Role | Merge rule |
|---|---|---|
| `main` | Stable development and release branch | PR only after protection is enabled |
| `feature/*` | User-visible capability | PR to `main` |
| `fix/*` | Bug fix | PR to `main` |
| `refactor/*` | Internal design cleanup | PR to `main` |
| `docs/*` | Documentation and workflow | PR to `main` |
| `chore/*` | Tooling, CI, template sync | PR to `main` |
| `release/*` | Release preparation | PR to `main` |

When `develop` is introduced, switch normal development PRs to
`feature|fix|refactor|docs|chore -> develop` and reserve `release/* -> main`
for releases.

## Issue And PR Links
- Normal development PRs use `Refs #<issue>`.
- Do not use `Fixes` or `Closes` in normal development PRs unless the task
  should close as soon as it reaches the base branch.
- Release PRs list closing issues with `Fixes #<issue>` or `Closes #<issue>`.

## Labels

Status:
- `status: backlog`
- `status: in progress`
- `status: in develop`
- `status: released`

Type:
- `type: feature`
- `type: bug`
- `type: chore`

Priority:
- `priority: high`
- `priority: medium`
- `priority: low`

Area:
- `area: cli`
- `area: dsp`
- `area: audio-host`
- `area: routing`
- `area: docs`
- `area: ci`

Create or update labels with:

```bash
./scripts/create-github-labels.sh
```

## Repository Settings
- Enable `Automatically delete head branches`.
- Protect `main` before using it as the public stable branch.
- If `develop` is created, protect it as the integration branch.
- Enable squash merge for normal work.
- Keep merge commits available for release PRs if release history needs an
  explicit merge point.

## Public Text Sanitization
Before creating or updating an issue, PR, or public comment:

1. Check changed files for local paths, secrets, and environment-specific
   hardcoding.
2. Check the commit range being published.
3. Check the exact text to be posted.

Use repo-relative paths and placeholders such as `<input-index>` or
`<output-device>` in public examples.
