# Scratch for macOS

Scratch is a personal build of [Quiet](https://github.com/s1dashu/quiet-md). [How to integrate upstream changes](UPSTREAM.md) explains branch policy and review. [Quiet's contributor guide](QUIET.md) covers the shared engine, design system, tests and vendor patches. Its product release and preview procedures apply to Quiet.

## Local build

Use the pinned Rust toolchain, Xcode with Metal support, and Python 3. If Xcode reports a missing Metal toolchain, run `xcodebuild -downloadComponent MetalToolchain`.

```sh
scripts/scratch/check.sh
scripts/scratch/install.sh
```

The check runs macOS Clippy, app, CLI and core tests, builds an ad hoc signed quick bundle under `dist/`, exercises the embedded CLI and runs the two-launch self-test in a disposable library. It does not install or sign with a personal certificate. Extra upstream checks remain useful for shared changes. Run them in isolation, for example:

```sh
( export QUIET_MD_HOME="$(mktemp -d)" && scripts/check.sh --dev )
```

The installer builds the locked release profile, signs locally with the first Apple Development identity, verifies the signature and CLI, then installs `/Applications/Scratch.app`. Quit Scratch before replacing an installed copy. The installer refuses a different bundle ID. It does not launch the app, update any PATH links, notarize, upload or publish. Re-run it at a revision you want to use. For a local build only:

```sh
SCRATCH_PROFILE=quick scripts/scratch/install.sh --build-only
```

This writes `dist/Scratch.app`. To select another certificate set `SCRATCH_SIGN_IDENTITY` to its codesigning identity or SHA-1. Use `-` for an explicit ad hoc signature. Never store credentials in the public fork.

**Use the Scratch scripts.** They enable Cargo's `scratch` feature on macOS. A plain upstream build, `scripts/preview.sh` and `scripts/release.sh` retain Quiet defaults and may access the user's Quiet data. The internal names `quiet_md`, `fdl_core` and `quiet_cli` stay in place. Both products currently inherit the same Cargo version.

## Interface languages

Follow [Quiet’s interface language conventions](../ARCHITECTURE.md#interface-languages) for every Scratch feature. Use the existing translation helpers and reuse shared keys. For a new fork-only string, write Simplified Chinese and English together at the call site and add the other eight translations to [the Scratch table](../../src/l10n/strings/scratch.rs) in `LANGS` order. Follow the [language glossaries](../l10n/). Use `localized_count!` for counts and keep named placeholders consistent. Store state and format messages at render time so changing the interface language also updates pending operations and errors. Preserve hashes, paths, and user content.

The Scratch checks use Quiet’s key scanner on `scratch.rs` files and Rust modules under `scratch/`. They also test registered translations, placeholders and plural forms. For changes inside shared files, run `python3 tools/l10n/keys.py --missing ko` and the other language codes listed in the architecture guide, checking the changed keys. Keep shared strings in Quiet’s existing feature tables when the feature moves upstream.

## Arrow shortcuts

Settings → Editing → **Auto-convert arrows** is off by default and works independently of Smart punctuation. In the note body, typing `->`, `<-` or `<->` inserts →, ← or ↔. A freshly converted ← becomes ↔ when you type `>` next. Titles, code and pasted text stay as written.

The `auto_arrows` tests cover saved preferences, typing, code, formatting and undo. An upstream option can replace this one if it supports all three sequences independently of Smart punctuation and preserves the saved choice.

## Reusing quick notes

In Settings → Editing → Quick notes, set **When a note already exists** to **Open existing note**. Use `YYYY.MM.DD` for a daily note or `[Inbox]` for a single inbox. The global shortcut and New Note Window both use the selected folder and expanded subfolder. The default **Create a new note** keeps numbered copies. An empty name format always creates a new note.

Scratch looks for the unnumbered Markdown or XML file. If both exist, Quick new decides which one to open. A reopened note starts at the end of the text. An open tab comes forward with its editing position intact. Remove empty notes on close applies only to notes created by that window.

Regression check: run `scripts/scratch/check.sh`, then in a disposable library open a named quick note twice, close it and open it again. Check that the same window comes forward on the second request and that typing after reopening appends to the single file. An upstream option with the same folder, filename and window behavior can replace this feature.

## Updating from About

Settings → About shows the Quiet base version and the first eight characters of the Scratch build commit. The installer marks a modified checkout. Opening About or pressing **Check Now** fetches commit history only from GitHub’s `jaehong21/scratch-md` main into a separate cache. The count is the number of commits reachable from that branch and missing from the build, including merged history. An unpublished build may have no comparable history. Settings → Changelog continues to show Quiet release notes.

**Update Scratch** builds the displayed revision locally and restarts when ready. **Switch to main** does the same for a build outside main. Both run the installer from the fork’s source, so use them only while you trust that repository. The app must be running from `/Applications/Scratch.app` with the local build tools and signing identity available. The first release build can take several minutes. You can keep editing during the build.

A temporary shallow clone leaves developer branches and edits alone. If main moved before cloning, check again. Before quitting, Scratch checks the signed bundle’s ID, revision and signing team, then uses the usual save flow. The macOS helper waits for exit, swaps the bundle and reopens it. Build failures leave the current app running. See `~/Library/Logs/scratch-md/update.log` for build output. Git history and Cargo artifacts under `~/Library/Caches/scratch-md/builds` can be removed while Scratch is closed.

The Scratch checks exercise an isolated Git history, failed fetches, the install location guard and signed revision metadata. Quiet’s release updater could replace this path only if it supported local builds of the fork by commit.

## Fork contracts

| Surface | Scratch behavior to preserve |
|---|---|
| macOS | Scratch.app, bundle ID `com.jaehong21.scratch`, URL scheme `scratchmd://`. Keep the existing artwork until the branding pass. |
| Notes | Default `~/Documents/Scratch`. No automatic adoption of Quiet.md or Quiet Notes. Preserve the compatible `.quiet` on-disk format inside a library. Opening an existing folder explicitly edits its real files. |
| Local state | Settings, folder list, recovery, device and cloud state under `~/Library/Application Support/scratch-md`. Separate caches, logs in `~/Library/Logs/scratch-md` and window-control scope. |
| Credentials | Keychain services `com.jaehong21.scratch.cloud` and `com.jaehong21.scratch.feishu`. No import of Quiet credentials. |
| Updates and reporting | User-initiated Scratch builds in About. No Quiet update, rollback, forced-update polling, old-bundle cleanup, app or CLI usage reporting, or crash uploads. Network features such as cloud sync, remote images and font downloads still use upstream providers when used. |
| CLI | `/Applications/Scratch.app/Contents/MacOS/scratch` uses the app's data and URL scheme. Settings → Agent can create `~/.local/bin/scratch` if free. Never replace `quiet`. Upstream guides and some strings still mention Quiet. Use `scratch` for this library. |

Tests must use a new temporary `QUIET_MD_HOME`. The upstream environment overrides still work in Scratch, including `QUIET_MD_FOLDERS` and `QUIET_CLOUD_HOME`. Never point those at a real library or account for tests. Run `--self-test` only with an empty temporary output directory. Do not run the test app on real notes.

For each new Scratch-only feature, record its purpose, regression check and whether an upstream equivalent can replace it. Keep product code separate from the shared engine where possible. Preserve the upstream license and asset notices. The included artwork and guide text are placeholders for personal use. Review [the third-party notices](../../THIRD_PARTY.md) before any distribution.
