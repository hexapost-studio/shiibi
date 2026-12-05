#!/bin/sh
# Construit shiibi.app (Apple Silicon + Intel) et l'image disque à glisser dans Applications.
#
#   sh packaging/macos.sh            ->  dist/shiibi.app  et  dist/shiibi-<version>-macos.dmg
#
# Prérequis : Rust (rustup) et les outils Xcode en ligne de commande.
# Signature : ad hoc (« - ») par défaut. Avec un certificat Developer ID, passer
# SHIIBI_SIGN="Developer ID Application: …" (puis notarisation, voir packaging/README.md).
set -eu
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
SIGN=${SHIIBI_SIGN:--}
APP=dist/shiibi.app
T=${CARGO_TARGET_DIR:-target}

rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null
cargo build --release -p shiibi --target aarch64-apple-darwin
cargo build --release -p shiibi --target x86_64-apple-darwin

mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/skins"
lipo -create -output "$APP/Contents/MacOS/shiibi" \
  "$T/aarch64-apple-darwin/release/shiibi" "$T/x86_64-apple-darwin/release/shiibi"

# personnages livrés (sans les planches d'aperçu)
for d in skins/*/; do
  id=$(basename "$d")
  mkdir -p "$APP/Contents/Resources/skins/$id"
  rsync -a --exclude apercus "$d" "$APP/Contents/Resources/skins/$id/"
done

# icône : packaging/icone-1024.png -> shiibi.icns
SET=dist/shiibi.iconset
mkdir -p "$SET"
for s in 16 32 128 256 512; do
  sips -z $s $s packaging/icone-1024.png --out "$SET/icon_${s}x${s}.png" >/dev/null
  d=$((s * 2))
  sips -z $d $d packaging/icone-1024.png --out "$SET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$SET" -o "$APP/Contents/Resources/shiibi.icns"

sed "s/@VERSION@/$VERSION/g" packaging/Info.plist > "$APP/Contents/Info.plist"
codesign --force --deep --options runtime --sign "$SIGN" "$APP"

# image disque : l'app + un raccourci vers Applications
STAGE=dist/dmg
mkdir -p "$STAGE"
rsync -a "$APP" "$STAGE/"
[ -L "$STAGE/Applications" ] || ln -s /Applications "$STAGE/Applications"
hdiutil create -volname "shiibi" -srcfolder "$STAGE" -ov -format UDZO "dist/shiibi-$VERSION-macos.dmg" >/dev/null
echo "dist/shiibi-$VERSION-macos.dmg"
