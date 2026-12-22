#!/bin/bash
# Build and sign locally. No launch, notarization, upload or global CLI install.
set -euo pipefail
cd "$(dirname "$0")/../.."
[[ "$(uname -s)" == Darwin ]] || { echo "Scratch requires macOS" >&2; exit 1; }
case "$#:${1:-}" in
  0:) dest=/Applications ;;
  1:--build-only) dest="$PWD/dist"; mkdir -p "$dest" ;;
  *) echo 'usage: scripts/scratch/install.sh [--build-only]' >&2; exit 2 ;;
esac
app="$dest/Scratch.app"
id=com.jaehong21.scratch
profile=${SCRATCH_PROFILE:-release}
case "$profile" in quick|release) ;; *) echo "Use quick or release" >&2; exit 2;; esac
check_destination() {
  if [[ -e "$app" || -L "$app" ]]; then
    if [[ -L "$app" || "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$app/Contents/Info.plist" 2>/dev/null)" != "$id" ]]; then
      echo "Refusing to replace an unrelated $app" >&2; exit 1
    fi
    if pgrep -f "^$app/Contents/MacOS/quiet_md( |$)" >/dev/null; then
      echo "Quit Scratch before installing." >&2; exit 1
    fi
  fi
}
check_destination
identity=${SCRATCH_SIGN_IDENTITY:-}
if [[ -z "$identity" ]]; then
  identity=$(security find-identity -v -p codesigning | awk '/"Apple Development:/ && !found {print $2; found=1}')
fi
[[ -n "$identity" ]] || { echo "Set SCRATCH_SIGN_IDENTITY to a signing identity or - for ad hoc." >&2; exit 1; }

SCRATCH_REVISION=$(git rev-parse --verify HEAD)
if [[ -n "$(git status --porcelain --untracked-files=normal)" ]]; then SCRATCH_REVISION+=-dirty; fi
export SCRATCH_REVISION
cargo build --locked --profile "$profile" --features scratch --bin quiet_md
binary="${CARGO_TARGET_DIR:-target}/$profile/quiet_md"
tmp=$(mktemp -d "$dest/.scratch-install.XXXXXXXX")
cleanup() {
  if [[ -d "$tmp/previous.app" && ! -e "$app" ]]; then mv "$tmp/previous.app" "$app" || return; fi
  rm -rf "$tmp"
}
trap cleanup EXIT
contents="$tmp/Scratch.app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"
cp "$binary" "$contents/MacOS/quiet_md"
ln -s quiet_md "$contents/MacOS/scratch"
cp LICENSE THIRD_PARTY.md "$contents/Resources/"
icons="$tmp/AppIcon.iconset"
mkdir "$icons"
for size in 16 32 128 256 512; do
  double=$((size * 2))
  sips -z "$size" "$size" assets/branding/app-icon.png --out "$icons/icon_${size}x${size}.png" >/dev/null
  sips -z "$double" "$double" assets/branding/app-icon.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$contents/Resources/AppIcon.icns"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
python3 - "$contents/Info.plist" "$id" "$version" "$SCRATCH_REVISION" <<'PY'
import plistlib, sys
path, identifier, version, revision = sys.argv[1:]
with open(path, 'wb') as f:
    plistlib.dump(dict(
        ScratchRevision=revision, CFBundleName='Scratch', CFBundleDisplayName='Scratch', CFBundleIdentifier=identifier,
        CFBundleExecutable='quiet_md', CFBundleIconFile='AppIcon', CFBundlePackageType='APPL',
        CFBundleVersion=version, CFBundleShortVersionString=version, LSMinimumSystemVersion='13.0',
        NSHighResolutionCapable=True, NSDocumentsFolderUsageDescription='Scratch saves notes in Documents/Scratch.',
        CFBundleURLTypes=[dict(CFBundleURLName=identifier+'.open', CFBundleURLSchemes=['scratchmd'])],
        CFBundleDocumentTypes=[dict(CFBundleTypeName=name, CFBundleTypeRole='Editor',
            LSHandlerRank='Alternate', LSItemContentTypes=[uti]) for name, uti in
            [('Markdown', 'net.daringfireball.markdown'), ('Folder', 'public.folder')]],
    ), f)
PY
plutil -lint "$contents/Info.plist"
codesign --force --sign "$identity" --timestamp=none "$tmp/Scratch.app"
codesign --verify --deep --strict "$tmp/Scratch.app"
# Refuse a stale upstream binary before replacing an installed build.
export QUIET_MD_HOME="$tmp/library" QUIET_CLOUD_HOME="$tmp/cloud" QUIET_MD_LOG_DIR="$tmp/logs"
mkdir "$QUIET_MD_HOME"
[[ "$("$contents/MacOS/quiet_md" --cli --version)" == "scratch $version" ]]
[[ "$("$contents/MacOS/scratch" --version)" == "scratch $version" ]]
check_destination
if [[ -d "$app" ]]; then mv "$app" "$tmp/previous.app"; fi
mv "$tmp/Scratch.app" "$app"
echo "Scratch $version ($profile) → $app"
