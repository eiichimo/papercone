# GitHub Labels

Run:

```bash
./scripts/create-github-labels.sh
```

For another repository:

```bash
./scripts/create-github-labels.sh --repo owner/repo
```

## Standard Labels

| Label | Purpose |
|---|---|
| `status: backlog` | Ready to prioritize |
| `status: in progress` | Active work |
| `status: in develop` | Integrated but not released |
| `status: released` | Included in a release |
| `type: feature` | New capability or enhancement |
| `type: bug` | Incorrect behavior or regression |
| `type: chore` | Tooling, workflow, dependencies, maintenance |
| `priority: high` | Important and time-sensitive |
| `priority: medium` | Normal scheduling priority |
| `priority: low` | Useful but not urgent |
| `area: cli` | CLI parsing, commands, output |
| `area: dsp` | DSP chain, presets, tests |
| `area: audio-host` | CPAL host, device streams, buffering |
| `area: routing` | Windows routing, virtual cable setup |
| `area: docs` | Documentation and runbooks |
| `area: ci` | GitHub Actions and automation |
