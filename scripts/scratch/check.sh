#!/bin/bash
# Run the fork contracts against an isolated, signed macOS bundle.
set -euo pipefail
cd "$(dirname "$0")/../.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export QUIET_MD_HOME="$tmp/library" QUIET_MD_LOG_DIR="$tmp/logs"
export QUIET_CLOUD_HOME="$tmp/cloud" QUIET_FEISHU_HOME="$tmp/feishu"
export QUIET_TELEMETRY_FILE="$tmp/cli.json" QUIET_APP_TELEMETRY_FILE="$tmp/app.json"
unset QUIET_MD_FOLDERS
mkdir "$QUIET_MD_HOME"
cmp AGENTS.md CLAUDE.md
git diff --check
git diff --cached --check
cargo clippy --locked --profile quick --features scratch -p quiet_md -p quiet_cli -p fdl_core --all-targets -- -D warnings
cargo test --locked --profile quick --features scratch -p quiet_md -p quiet_cli -p fdl_core
SCRATCH_PROFILE=quick SCRATCH_SIGN_IDENTITY="${SCRATCH_SIGN_IDENTITY:--}" scripts/scratch/install.sh --build-only
app="$PWD/dist/Scratch.app"
cli="$app/Contents/MacOS/scratch"
[[ "$(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist")" == com.jaehong21.scratch ]]
[[ "$(plutil -extract CFBundleURLTypes.0.CFBundleURLSchemes.0 raw "$app/Contents/Info.plist")" == scratchmd ]]
[[ "$("$cli" telemetry status)" == "usage counting: off (Scratch)" ]]
"$cli" new Smoke --kind md --md 'Scratch smoke test'
"$cli" read Smoke | grep -F 'Scratch smoke test'
"$cli" open Smoke --dry-run --json | python3 -c 'import json, sys; result = json.load(sys.stdin); assert result["url"].startswith("scratchmd://open?") and not result["launched"]'
"$app/Contents/MacOS/quiet_md" --self-test "$tmp/self-test"
[[ ! -e "$QUIET_TELEMETRY_FILE" && ! -e "$QUIET_APP_TELEMETRY_FILE" ]]
echo "Scratch checks passed."
