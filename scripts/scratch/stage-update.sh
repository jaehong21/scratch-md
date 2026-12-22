#!/bin/bash
# Embedded in Scratch. Build the revision offered in About, never a developer checkout.
set -euo pipefail
revision=$1
cache=$2
ready=$3
[[ "$revision" =~ ^[0-9a-f]{40}$ && ! -e "$ready" && ! -L "$ready" ]] || exit 1
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$HOME/.nix-profile/bin:$PATH"
export GIT_TERMINAL_PROMPT=0 CARGO_TARGET_DIR="$cache/target" SCRATCH_PROFILE=release
unset QUIET_MD_FOLDERS GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
work=$(mktemp -d "$cache/build.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
git -c http.lowSpeedLimit=1024 -c http.lowSpeedTime=60 clone --depth=1 --no-tags --branch main \
  "$4" source
cd source
if [[ "$(git rev-parse HEAD)" != "$revision" ]]; then
  echo "Scratch main changed. Check again." >&2; exit 1
fi
scripts/scratch/install.sh --build-only
app=dist/Scratch.app
[[ ! -L "$app" && "$(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist")" == com.jaehong21.scratch ]]
[[ "$(plutil -extract ScratchRevision raw "$app/Contents/Info.plist")" == "$revision" ]]
codesign --verify --deep --strict "$app"
mv "$app" "$ready"
