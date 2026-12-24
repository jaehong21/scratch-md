# Scratch

Personal macOS fork of Quiet. Read README.md, docs/ARCHITECTURE.md and [Quiet's contributor rules](docs/scratch/QUIET.md) first. Scratch rules here take precedence for this fork.

- `origin/main` is Scratch. `upstream/main` is read-only Quiet. Keep sync PRs separate and preserve ancestry with a merge commit. See [the sync runbook](docs/scratch/UPSTREAM.md).
- **Every PR must target `jaehong21/scratch-md`, including upstream sync PRs.** Never open a PR against `s1dashu/quiet-md`. Verify the base repository before creating a PR. With GitHub CLI, always use `gh pr create -R jaehong21/scratch-md`.
- Build with `--features scratch`. Use [Scratch's scripts and checks](docs/scratch/README.md). Keep upstream edits small. For each Scratch feature or fix, update [FEATURES.md](docs/scratch/FEATURES.md) with the expected behavior, regression check and when an upstream change could replace the local patch.
- Integrate all new or changed Scratch UI text, including errors, with [Quiet’s i18n system](docs/ARCHITECTURE.md#interface-languages). Use `l10n::tr`, `localized_format!` and `localized_count!` at render time. Reuse existing keys or add all eight translations to `src/l10n/strings/scratch.rs` following `docs/l10n/`. Avoid per-language branches. Verify all ten languages with the Scratch checks.
- Use a temporary `QUIET_MD_HOME` for tests. Never touch real Scratch or Quiet libraries. Do not run rustfmt.
- After every UI change, capture the updated Scratch build with sample data in a temporary library and include the screenshot in the final reply without waiting for the user to ask. Use [the screenshot harness](tools/harness/README.md) and include a close-up when the change is hard to see at full-window size. If capture fails, explain why and what remains unverified.
- Commit, push, install or publish only when requested. Keep AGENTS.md and CLAUDE.md identical.
