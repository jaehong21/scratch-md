# Keeping Scratch current

[Scratch](https://github.com/jaehong21/scratch-md) owns `origin/main`. Develop features on short-lived `feat/*` or `fix/*` branches from there. [Quiet](https://github.com/s1dashu/quiet-md) supplies `upstream/main`. There is no mirror branch in the fork. Keep the default branch, signed builds and install schedule under Scratch's control.

Keep each Scratch feature independently testable. Put its implementation and tests in dedicated files where practical, leaving small calls in shared Quiet code. If the same lines conflict repeatedly, look for a way to move the Scratch logic behind one function. [Vivaldi's Chromium workflow](https://vivaldi.com/blog/lets-go-under-the-browser-hood-with-vivaldis-yngve/) explains why this reduces conflicts.

## Set up each clone once

From the Scratch checkout, check `git remote -v` first. Origin must be `jaehong21/scratch-md`. Skip the add command if upstream already points at Quiet.

```sh
git remote add -t main upstream https://github.com/s1dashu/quiet-md.git
git remote set-url --push upstream DISABLED
git config --local remote.pushDefault origin
gh repo set-default jaehong21/scratch-md
git config --local rerere.enabled true
git config --local rerere.autoUpdate false
git config --local merge.conflictStyle zdiff3
git fetch --no-tags upstream main
```

These settings belong to this clone. Review reused conflict resolutions before staging them. Never force-sync the fork, reset its main to Quiet or push to upstream. Specify `-R jaehong21/scratch-md` for fork PRs, since the GitHub CLI can select the parent.

## Decide what to merge

Merge reviewed Quiet main commits so each sync records exactly which upstream history it includes. Start with a manual check each day and a sync every two or three days, sooner for important fixes. Keep at most one sync PR open.

```sh
scripts/scratch/sync-upstream.sh
git log --oneline origin/main..upstream/main
git diff --stat upstream/main...origin/main
gh run list -R s1dashu/quiet-md --workflow ci.yml --branch main --limit 12
```

The script fetches the two main refs and trial-merges their committed tips. It excludes local work. A conflict returns a nonzero exit status. The three-dot diff shows Scratch's changes since the common ancestor.

Pick a reviewed main SHA. Check exactly which upstream jobs passed for it. Push CI is lighter than nightly or manually dispatched CI. Use releases as prompts to review the changes. Quiet cuts separate [release branches](../RELEASE.md) and cherry-picks changes back. The tags need not be ancestors of one another. For a release-only fix check `git cherry upstream/main <tag>` after fetching that tag. A minus means an equivalent patch is already present. Prefer waiting for main. Document any urgent cherry-pick with its source SHA and removal condition.

## Release version check

Use Git 2.38+ for `merge-tree --write-tree`. The helper checks what a trial merge of the stable tag into reviewed Quiet main would add. Each `zdiff3` release hunk must match its ancestor or have a reviewed exception bound to the release commit, path and exact three sides. Trace each exception to an integrated fix, test its replacement and verify the resolved file matches main byte for byte. Other conflicts require review before publication. File mode changes and changes beyond the seven expected version fields block the version bump. The patch is built from Scratch's index because its prior stable version may differ from Quiet main's.

Even after `Already integrated.`, check `gh release view -R s1dashu/quiet-md --json tagName`. If the stable version is newer than Scratch, run `python3 scripts/scratch/quiet-release.py <reviewed-main-sha> <tag>` from the repo root. It fetches the tag without creating a local tag and checks for exact version-only changes to the three manifests, lockfile and Windows installer. For example, `cca42574 v0.2.17` passes; `36fbe1d9 v0.2.17` must fail because it lacks a Markdown fix. If validation fails, leave the release alert intact and review the differences separately.

After resolving the main merge, repeat the command with `--apply` and inspect the staged changes before testing. If only the version changed, create `sync/quiet-version-<version>` from `origin/main` in a clean isolated checkout and use the same command with `--apply`. Use a regular `chore: align Quiet release version <version>` commit for this metadata-only PR. Never merge the release branch. If the patch does not apply cleanly, stop for review. Skip this step when Scratch already carries the version.

## Prepare a local merge

Start clean, with local main aligned to origin/main. Finish unrelated work separately. For risky changes such as a storage migration, [establish a baseline](https://cohere.com/blog/automating-fork-maintenance-with-ai-agents) on this Scratch revision first. Run the affected feature's test and record the result. For a manual check, use a disposable fixture and save a pristine copy for the second run.

Pass the SHA you checked to avoid a newer fetch moving the target.

```sh
scripts/scratch/sync-upstream.sh --start <reviewed-main-sha>
git status
git diff --cached --stat
```

This creates `sync/quiet-YYYY-MM-DD-<sha>` from origin/main and runs `git merge --no-ff --no-commit`. Omitting the SHA picks the latest upstream/main. No commit, push, PR or install happens. To abandon a pending merge, use `git merge --abort` and switch back to the previous branch.

## Review the merge

Resolve conflicts by intent, following the [Ragnarok Offline runbook](https://github.com/Flux159/ragnarokoffline.app/blob/272d8b67fe08e3573bc2611ebe12d1f965ed3c04/docs/UPSTREAM_SYNC.md#2-merge). Avoid blanket ours/theirs resolutions.

- If Quiet fixed the same bug, verify the Scratch use case with a regression test before dropping our patch.
- If Quiet changed the same code for another reason, preserve both behaviors.
- If the intent is unclear, preserve the Scratch behavior and flag the file and open question in the PR for review before landing.

Stage the resolutions. While the merge is pending, compare the remaining Scratch changes against the exact Quiet commit being merged.

```sh
git diff --cached --check
git diff --stat MERGE_HEAD...HEAD    # Scratch changes before the merge
git diff --cached --stat MERGE_HEAD  # Scratch changes after resolution
```

For each missing path, check whether Quiet absorbed the change, the code moved, or the merge dropped a Scratch feature. Even identical counts can hide a lost check. Adapt [Tor Browser's patch review](https://www.pierov.org/2024/06/19/range-diff-tricks/) by comparing the actual Scratch changes in shared files before and after resolution. For example, if Quiet changed URL parsing, check that Scratch still rejects `quietmd://` links.

```sh
git diff MERGE_HEAD...HEAD -- crates/core/src/app_url.rs
git diff --cached MERGE_HEAD -- crates/core/src/app_url.rs
```

Even after a clean merge, review storage migrations, network calls, new state paths, updater entry points, Keychain services, dependencies, signing scripts and workflows. Keep the root Scratch README notice. When upstream changes its agent rules, review them into [QUIET.md](QUIET.md) and keep our short root files identical.

Run `scripts/scratch/check.sh` and the applicable [upstream checks](QUIET.md) with a temporary library. Repeat any baseline check with the same inputs in a fresh temporary directory. Investigate unexpected changes in the output even if the build passes. Review affected entries in [Scratch features and fixes](FEATURES.md), run any manual checks they describe and update the entries for patches replaced by Quiet. If you find a regression, add a test that catches it before the next sync. [Forca's postmortem](https://whitepapers.exowatt.com/papers/forca) shows how an untested feature disappeared during a merge.

Use local checks as the PR gate. Resolve failures and rerun the affected checks before pushing. Record the results in the PR and leave Scratch GitHub Actions disabled.

## Land and install

`--start` stages the reviewed SHA in `scripts/scratch/quiet-main.txt`, including during conflict resolution. Check that it matches `MERGE_HEAD`. Before pushing run `python3 scripts/scratch/quiet-release.py <reviewed-main-sha> <tag> --verify HEAD`. Repeat with `--verify origin/main` after landing, using the same SHA and tag. Expect the verified version and zero behind the reviewed SHA. Put **Create a merge commit** in the PR title and first line.

If the recorded SHA is missing from main history, stop. Check the previous PR's merge method. For a confirmed squash, require identical trees and first parents on the original merge and squash, the reviewed Quiet SHA as the original second parent and the squash in Scratch main history. Only with explicit approval, restore that exact parent on a separate branch with `git merge --no-ff --no-commit -s ours <original-second-parent>` and verify `git write-tree` equals `HEAD^{tree}` before further edits. Never use this to skip new upstream changes.

1. Once authorized, commit the pending merge with a conventional message such as `chore: merge Quiet main 9f82e17e`. Verify `git merge-base --is-ancestor <reviewed-main-sha> HEAD`.
2. Push the sync branch to origin and target **jaehong21/scratch-md:main**. Record both SHAs, conflicts, dropped patches, test results and any migrations in the PR. Use **Create a merge commit** for sync PRs. Squash and rebase lose the parent relationship. Feature PRs may be squashed.
3. After integration fetch origin again and verify the same ancestor check against origin/main. Install separately when ready. Keep the previous working Scratch revision handy and back up notes before a format migration. Rolling back the executable cannot undo data changes.
