#!/bin/bash
# Rechnungswerk für macOS bauen (Apple Silicon + Intel in einer App) und als DMG verpacken.
# Aufruf im Terminal:  bash macos/build_mac.sh      (im Ordner "app")
set -e
cd "$(dirname "$0")/.."
VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust ist noch nicht installiert. Bitte zuerst ausführen:"
  echo "  xcode-select --install"
  echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  exit 1
fi

echo "==> Rechnungswerk $VERSION wird gebaut …"
rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin

OUT="dist/macos"
STAGE="$OUT/dmg"
APP="$OUT/Rechnungswerk.app"
# start from a clean output folder (only files this script created before)
if [ -d "$OUT" ]; then rm -r "$OUT"; fi
mkdir -p "$STAGE" "$APP/Contents/MacOS" "$APP/Contents/Resources"

# one program file for both processor types
lipo -create -output "$APP/Contents/MacOS/Rechnungswerk" \
  target/aarch64-apple-darwin/release/Rechnungswerk \
  target/x86_64-apple-darwin/release/Rechnungswerk

# program icon
ICONSET="$OUT/Rechnungswerk.iconset"
mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  sips -z $s $s assets/rechnungswerk_1024.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  d=$((s * 2))
  sips -z $d $d assets/rechnungswerk_1024.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/Rechnungswerk.icns"
rm -r "$ICONSET"

sed "s/__VERSION__/$VERSION/g" macos/Info.plist > "$APP/Contents/Info.plist"
printf 'APPL????' > "$APP/Contents/PkgInfo"

# ad-hoc signature (needed on Apple Silicon); no Apple developer account required
codesign --force --deep --sign - "$APP"

# DMG content: app + link to "Programme" + ready-made portable folder
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Programme"
PORT="$STAGE/Portabel (USB-Stick)/Rechnungswerk"
mkdir -p "$PORT"
cp -R "$APP" "$PORT/"
printf 'Diese Datei schaltet den portablen Modus ein. Alle Daten bleiben im Ordner "Daten" neben dem Programm.\n' > "$PORT/portable.txt"
cp macos/Liesmich_portabel.txt "$PORT/Liesmich.txt"
cp macos/Freigeben.command "$PORT/Freigeben.command"
chmod +x "$PORT/Freigeben.command"
cp macos/Liesmich_Mac.txt "$STAGE/Liesmich.txt"

DMG="dist/Rechnungswerk-$VERSION.dmg"
hdiutil create -volname "Rechnungswerk $VERSION" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
rm -r "$STAGE"
echo "==> Fertig: $DMG"
echo "    (zusätzlich liegt die App unter $APP)"
