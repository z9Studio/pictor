#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET=""
PROFILE="dist"
OUT_DIR="${ROOT_DIR}/dist"
SKIP_BUILD=0

while [[ $# -gt 0 ]]; do
    case "$1" in
        --target)
            TARGET="${2:?missing --target value}"
            shift 2
            ;;
        --profile)
            PROFILE="${2:?missing --profile value}"
            shift 2
            ;;
        --out-dir)
            OUT_DIR="${2:?missing --out-dir value}"
            shift 2
            ;;
        --skip-build)
            SKIP_BUILD=1
            shift
            ;;
        *)
            echo "Unknown option: $1" >&2
            exit 1
            ;;
    esac
done

VERSION="$(sed -nE 's/^version = "([^"]+)"/\1/p' "${ROOT_DIR}/Cargo.toml" | head -n 1)"
if [[ -z "$VERSION" ]]; then
    echo "Failed to read workspace version from Cargo.toml" >&2
    exit 1
fi

if [[ -z "$TARGET" ]]; then
    HOST_ARCH="$(uname -m)"
    if [[ "$HOST_ARCH" == "arm64" ]]; then
        TARGET="aarch64-apple-darwin"
    else
        TARGET="x86_64-apple-darwin"
    fi
fi

case "$TARGET" in
    aarch64-apple-darwin) ARCH_LABEL="arm64" ;;
    x86_64-apple-darwin) ARCH_LABEL="x86_64" ;;
    *) ARCH_LABEL="$TARGET" ;;
esac

if [[ "$SKIP_BUILD" -eq 0 ]]; then
    echo "Building Pictor ${VERSION} (${TARGET}, profile=${PROFILE})..."
    cargo build --locked --profile "$PROFILE" --target "$TARGET" -p pictor \
        --manifest-path "${ROOT_DIR}/Cargo.toml"
fi

BIN_PATH="${ROOT_DIR}/target/${TARGET}/${PROFILE}/pictor"
if [[ ! -f "$BIN_PATH" ]]; then
    echo "Missing compiled binary at ${BIN_PATH}" >&2
    exit 1
fi

mkdir -p "$OUT_DIR"
APP_BUNDLE="${OUT_DIR}/Pictor.app"
DMG_PATH="${OUT_DIR}/Pictor-${VERSION}-macos-${ARCH_LABEL}.dmg"
DMG_STAGE="${OUT_DIR}/.dmg-stage-${ARCH_LABEL}"

rm -rf "$APP_BUNDLE" "$DMG_PATH" "$DMG_STAGE"
mkdir -p "${APP_BUNDLE}/Contents/MacOS" "${APP_BUNDLE}/Contents/Resources"

cp "$BIN_PATH" "${APP_BUNDLE}/Contents/MacOS/pictor"
chmod +x "${APP_BUNDLE}/Contents/MacOS/pictor"
cp "${ROOT_DIR}/assets/macos/Pictor.icns" "${APP_BUNDLE}/Contents/Resources/Pictor.icns"
cp "${ROOT_DIR}/assets/macos/Info.plist" "${APP_BUNDLE}/Contents/Info.plist"
cp "${ROOT_DIR}/LICENSE-MIT" "${ROOT_DIR}/LICENSE-APACHE" "${APP_BUNDLE}/Contents/Resources/"
cargo about generate --workspace --fail --locked --manifest-path "${ROOT_DIR}/Cargo.toml" \
    -c "${ROOT_DIR}/.github/licenses/about.toml" "${ROOT_DIR}/.github/licenses/about.hbs" \
    -o "${APP_BUNDLE}/Contents/Resources/THIRD-PARTY-LICENSES.html"
printf 'APPL????' > "${APP_BUNDLE}/Contents/PkgInfo"

/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString ${VERSION}" "${APP_BUNDLE}/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleVersion ${VERSION}" "${APP_BUNDLE}/Contents/Info.plist"
plutil -lint "${APP_BUNDLE}/Contents/Info.plist"

# Without a Developer ID the app is signed for this Mac only, and macOS warns people who download it.
SIGN_ID="${APPLE_SIGNING_IDENTITY:--}"
if [[ "$SIGN_ID" == "-" ]]; then
    codesign --force --deep --sign - "$APP_BUNDLE"
else
    codesign --force --deep --options runtime --timestamp --sign "$SIGN_ID" "$APP_BUNDLE"
fi
codesign --verify --deep --strict "$APP_BUNDLE"

mkdir -p "$DMG_STAGE"
cp -R "$APP_BUNDLE" "${DMG_STAGE}/Pictor.app"
ln -s /Applications "${DMG_STAGE}/Applications"
hdiutil create -volname "Pictor ${VERSION}" -srcfolder "$DMG_STAGE" -ov -format UDZO "$DMG_PATH" >/dev/null
rm -rf "$DMG_STAGE"

echo "Packaged:"
echo "  App: ${APP_BUNDLE}"
echo "  DMG: ${DMG_PATH}"
