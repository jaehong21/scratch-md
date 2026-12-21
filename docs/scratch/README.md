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

## Fork contracts

| Surface | Scratch behavior to preserve |
|---|---|
| macOS | Scratch.app, bundle ID `com.jaehong21.scratch`, URL scheme `scratchmd://`. Keep the existing artwork until the branding pass. |
| Notes | Default `~/Documents/Scratch`. No automatic adoption of Quiet.md or Quiet Notes. Preserve the compatible `.quiet` on-disk format inside a library. Opening an existing folder explicitly edits its real files. |
| Local state | Settings, folder list, recovery, device and cloud state under `~/Library/Application Support/scratch-md`. Separate caches, logs in `~/Library/Logs/scratch-md` and window-control scope. |
| Credentials | Keychain services `com.jaehong21.scratch.cloud` and `com.jaehong21.scratch.feishu`. No import of Quiet credentials. |
| Updates and reporting | No Quiet update, rollback, forced-update polling, old-bundle cleanup, app or CLI usage reporting, or crash uploads. Network features such as cloud sync, remote images and font downloads still use upstream providers when used. |
| CLI | `/Applications/Scratch.app/Contents/MacOS/scratch` uses the app's data and URL scheme. Settings → Agent can create `~/.local/bin/scratch` if free. Never replace `quiet`. Upstream guides and some strings still mention Quiet. Use `scratch` for this library. |

Tests must use a new temporary `QUIET_MD_HOME`. The upstream environment overrides still work in Scratch, including `QUIET_MD_FOLDERS` and `QUIET_CLOUD_HOME`. Never point those at a real library or account for tests. Run `--self-test` only with an empty temporary output directory. Do not run the test app on real notes.

For each new Scratch-only feature, record its purpose, regression check and whether an upstream equivalent can replace it. Keep product code separate from the shared engine where possible. Preserve the upstream license and asset notices. The included artwork and guide text are placeholders for personal use. Review [the third-party notices](../../THIRD_PARTY.md) before any distribution.
