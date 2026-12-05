#!/bin/sh
# Construit l'AppImage Linux (un seul fichier, aucun droit administrateur) et une archive .tar.gz.
#
#   sh packaging/linux.sh   ->  dist/shiibi-linux-x86_64.AppImage  et  dist/shiibi-linux-x86_64.tar.gz
#
# Prérequis : Rust ; pour l'AppImage, appimagetool (variable APPIMAGETOOL, ou dans le PATH).
# Sans appimagetool, seule l'archive .tar.gz est produite.
# À l'exécution : un bureau X11 ou Wayland (via XWayland) ; l'icône de menu passe par
# StatusNotifierItem (KDE, Xfce, Cinnamon, GNOME avec l'extension AppIndicator).
set -eu
cd "$(dirname "$0")/.."
T=${CARGO_TARGET_DIR:-target}
ARCH=$(uname -m)
cargo build --release -p shiibi

APPDIR=dist/shiibi.AppDir
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/shiibi/skins" "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps"
cp "$T/release/shiibi" "$APPDIR/usr/bin/shiibi"
# personnages livrés (sans les planches d'aperçu)
tar -C skins --exclude apercus -cf - . | tar -C "$APPDIR/usr/share/shiibi/skins" -xf -
cp packaging/shiibi-256.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/shiibi.png"
cp packaging/shiibi-256.png "$APPDIR/shiibi.png"
cp packaging/shiibi.desktop "$APPDIR/usr/share/applications/shiibi.desktop"
cp packaging/shiibi.desktop "$APPDIR/shiibi.desktop"
cp packaging/AppRun "$APPDIR/AppRun"
chmod +x "$APPDIR/AppRun"

# archive simple (pour qui préfère décompresser)
tar -C dist -czf "dist/shiibi-linux-$ARCH.tar.gz" --transform "s,^shiibi.AppDir,shiibi," shiibi.AppDir
echo "dist/shiibi-linux-$ARCH.tar.gz"

TOOL=${APPIMAGETOOL:-$(command -v appimagetool || true)}
if [ -z "$TOOL" ]; then
  echo "appimagetool introuvable : AppImage non construite"
  exit 0
fi
ARCH=$ARCH "$TOOL" --no-appstream "$APPDIR" "dist/shiibi-linux-$ARCH.AppImage"
echo "dist/shiibi-linux-$ARCH.AppImage"
