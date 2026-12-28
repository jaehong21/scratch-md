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
python3 -B scripts/scratch/test-quiet-release.py
recorded=$(cat scripts/scratch/quiet-main.txt)
[[ "$recorded" =~ ^[0-9a-f]{40}$ ]]
if ! git merge-base --is-ancestor "$recorded" HEAD; then
  [[ "$(git rev-parse -q --verify MERGE_HEAD)" == "$recorded" ]] || {
    echo "Missing recorded Quiet history: $recorded (check for a squashed sync)." >&2
    exit 1
  }
fi
# Scope missing translations to fork files so an upstream sync can carry unfinished Quiet strings.
python3 -B - <<'PYTHON'
from tools.l10n import keys
from pathlib import Path
def scratch(location):
    path = Path(location.split(":", 1)[0])
    return path.stem == "scratch" or "scratch" in path.parts
required = {k for k, entry in keys.collect().items() if any(map(scratch, entry["at"]))}
for lang in keys.LANGS:
    missing = required - keys.translated(lang)
    if missing:
        raise SystemExit(f"Missing Scratch translations ({lang}): {sorted(missing)}")
PYTHON
cargo clippy --locked --profile quick --features scratch -p quiet_md -p quiet_cli -p fdl_core --all-targets -- -D warnings
cargo test --locked --profile quick --features scratch -p quiet_md -p quiet_cli -p fdl_core
SCRATCH_PROFILE=quick SCRATCH_SIGN_IDENTITY="${SCRATCH_SIGN_IDENTITY:--}" scripts/scratch/install.sh --build-only
app="$PWD/dist/Scratch.app"
cli="$app/Contents/MacOS/scratch"
revision=$(plutil -extract ScratchRevision raw "$app/Contents/Info.plist")
[[ "${revision%-dirty}" == "$(git rev-parse HEAD)" ]]
[[ "$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")" == "$("$cli" --version | awk '{print $2}')" ]]
[[ "$(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist")" == com.jaehong21.scratch ]]
[[ "$(plutil -extract CFBundleURLTypes.0.CFBundleURLSchemes.0 raw "$app/Contents/Info.plist")" == scratchmd ]]
python3 - "$app/Contents/Info.plist" <<'PYTHON'
import plistlib, sys
with open(sys.argv[1], 'rb') as f:
    types = plistlib.load(f)['CFBundleDocumentTypes']
assert any('com.adobe.pdf' in t.get('LSItemContentTypes', []) for t in types)
assert all(t['LSHandlerRank'] == 'Alternate' for t in types)
PYTHON
[[ "$("$cli" telemetry status)" == "usage counting: off (Scratch)" ]]
"$cli" new Smoke --kind md --md 'Scratch smoke test'
"$cli" read Smoke | grep -F 'Scratch smoke test'
"$cli" open Smoke --dry-run --json | python3 -c 'import json, sys; result = json.load(sys.stdin); assert result["url"].startswith("scratchmd://open?") and not result["launched"]'
"$app/Contents/MacOS/quiet_md" --self-test "$tmp/self-test"
[[ ! -e "$QUIET_TELEMETRY_FILE" && ! -e "$QUIET_APP_TELEMETRY_FILE" ]]
echo "Scratch checks passed."
