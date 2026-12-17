#!/bin/sh
set -eu
: "${RUST_ANYTHING_BIN:?Set RUST_ANYTHING_BIN to the tested local CLI}"
app="${1:-$HOME/Applications/Rustify.app}"
if test -e "$app"; then echo "Choose an unused .app path" >&2; exit 1; fi
cargo build --locked
mkdir -p "$app/Contents/MacOS"
cp "${CARGO_TARGET_DIR:-target}/debug/rustify-desktop" "$app/Contents/MacOS/"
cp "$RUST_ANYTHING_BIN" "$app/Contents/MacOS/rust-anything"
cat >"$app/Contents/MacOS/Rustify" <<'SH'
#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PATH="$PWD:/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$HOME/.local/bin:/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:/usr/local/bin:$PATH"
exec "$PWD/rustify-desktop"
SH
chmod +x "$app/Contents/MacOS/Rustify"
cat >"$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Rustify</string>
<key>CFBundleIdentifier</key><string>dev.erkamyaman.rustify.preview</string>
<key>CFBundleExecutable</key><string>Rustify</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
