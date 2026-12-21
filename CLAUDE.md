# Scratch

Personal macOS fork of Quiet. Read README.md, docs/ARCHITECTURE.md and [Quiet's contributor rules](docs/scratch/QUIET.md) first. Scratch rules here take precedence for this fork.

- `origin/main` is Scratch. `upstream/main` is read-only Quiet. Keep sync PRs separate and preserve ancestry with a merge commit. See [the sync runbook](docs/scratch/UPSTREAM.md).
- Build with `--features scratch`. Use [Scratch's scripts and checks](docs/scratch/README.md). Keep upstream edits small and document fork-only behavior there.
- Use a temporary `QUIET_MD_HOME` for tests. Never touch real Scratch or Quiet libraries. Do not run rustfmt.
- Commit, push, install or publish only when requested. Keep AGENTS.md and CLAUDE.md identical.
