# Scratch for macOS

Scratch is a personal build of [Quiet](https://github.com/s1dashu/quiet-md). [Scratch features and fixes](FEATURES.md) lists the differences to preserve. [How to integrate upstream changes](UPSTREAM.md) explains branch policy and review. [Quiet's contributor guide](QUIET.md) covers the shared engine, design system, tests and vendor patches. Its product release and preview procedures apply to Quiet.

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

## Test isolation

Tests must use a new temporary `QUIET_MD_HOME`. The upstream environment overrides still work in Scratch, including `QUIET_MD_FOLDERS` and `QUIET_CLOUD_HOME`. Never point those at a real library or account for tests. Run `--self-test` only with an empty temporary output directory. Do not run the test app on real notes.

## Contributing

Update [Scratch features and fixes](FEATURES.md) with each fork-specific change. Keep product code separate from the shared engine where possible. Preserve the upstream license and asset notices. The included artwork and guide text are placeholders for personal use. Review [the third-party notices](../../THIRD_PARTY.md) before any distribution.
