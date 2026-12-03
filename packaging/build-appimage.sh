#!/usr/bin/env bash
# Baut aquarium als AppImage (x86_64, Linux).
#
# Voraussetzungen: cargo, GTK4-Entwicklungspakete (libgtk-4-dev),
# glib-compile-schemas, network (lädt linuxdeploy & appimagetool).
#
# Aufruf: ./packaging/build-appimage.sh
set -euo pipefail

APP=aquarium
APPID=org.jonas.aquarium
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
APPDIR=packaging/AppDir

# Architektur-Tag für die Tool-Namen
ARCH=$(uname -m)
case "$ARCH" in
  x86_64) TAG=x86_64 ;;
  aarch64) TAG=aarch64 ;;
  *) echo "Unbekannte Architektur: $ARCH"; exit 1 ;;
esac

cd "$(dirname "$0")/.."

# 1. Release-Binary bauen
cargo build --release
BIN=target/release/$APP

# 2. AppDir-Struktur
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" \
         "$APPDIR/usr/share/applications" \
         "$APPDIR/usr/share/metainfo" \
         "$APPDIR/usr/share/icons/hicolor/scalable/apps" \
         "$APPDIR/usr/share/icons/hicolor/512x512/apps" \
         "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
         "$APPDIR/usr/share/icons/hicolor/128x128/apps"

install -m 755 "$BIN" "$APPDIR/usr/bin/$APP"
install -m 644 "packaging/$APPID.desktop" "$APPDIR/usr/share/applications/"
install -m 644 "packaging/aquarium-icon.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/$APPID.svg"
install -m 644 "packaging/aquarium.png"     "$APPDIR/usr/share/icons/hicolor/512x512/apps/$APPID.png"
install -m 644 "packaging/aquarium-256.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/$APPID.png"
install -m 644 "packaging/aquarium-128.png" "$APPDIR/usr/share/icons/hicolor/128x128/apps/$APPID.png"

# AppStream-Metadaten
cat > "$APPDIR/usr/share/metainfo/$APPID.appdata.xml" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>$APPID</id>
  <name>$APP</name>
  <developer_name>Jonas</developer_name>
  <summary>Datei-Explorer im Liquid-Glass-Design</summary>
  <description>
    <p>
      aquarium ist ein kompakter GTK4-Datei-Explorer mit dunklem
      Liquid-Glass-Look: Sidebar mit Orten, Pfadleiste, Toolbar und
      Detailansicht (Name, Typ, Größe).
    </p>
  </description>
  <metadata_license>MIT</metadata_license>
  <project_license>MIT</project_license>
  <url type="homepage">https://github.com/adr-io/aquarium</url>
  <launchable type="desktop-id">$APPID.desktop</launchable>
  <releases>
    <release version="$VERSION" date="$(date +%F)"/>
  </releases>
</component>
EOF

# 3. linuxdeploy + GTK-Plugin laden (wird gecacht)
mkdir -p packaging/tools
cd packaging/tools
if [ ! -x "linuxdeploy-$TAG.AppImage" ]; then
  curl -sLO "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-$TAG.AppImage"
fi
if [ ! -f linuxdeploy-plugin-gtk.sh ]; then
  curl -sLO "https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/master/linuxdeploy-plugin-gtk.sh"
fi
chmod +x "linuxdeploy-$TAG.AppImage" linuxdeploy-plugin-gtk.sh
cd ../..

# 4. Bundling + AppImage bauen
# Update-Unterstützung (AppImageUpdate):
#   - Dateiname OHNE Version, damit der Updater in-place aktualisieren kann
#   - Embedded Update-Info zeigt auf das GitHub-Release (latest) mit .zsync
#   - Überschreibbar:
#       UPDINFO_GH="owner|repo" ./packaging/build-appimage.sh     # GitHub-Release
#       UPDINFO_RAW='zsync|https://host/pfad/x.zsync' ./…       # beliebige URL
UPDINFO_GH=${UPDINFO_GH:-"adr-io|aquarium"}
if [ -n "${UPDINFO_RAW:-}" ]; then
  export LDAI_UPDATE_INFORMATION="$UPDINFO_RAW"
else
  export LDAI_UPDATE_INFORMATION="gh-releases-zsync|${UPDINFO_GH}|latest|$APP-$TAG.AppImage.zsync"
fi
# LDAI_NO_APPSTREAM: appstreamcli validiert auch Warnungen (z. B. "URL nicht
# erreichbar") als Fehler. Solange die Repo-URL noch nicht öffentlich ist,
# überspringen wir die Prüfung – die Metadaten selbst liegen korrekt bei.
export LDAI_NO_APPSTREAM=1
export LDAI_OUTPUT="$APP-$TAG.AppImage"
export VERSION
packaging/tools/linuxdeploy-$TAG.AppImage \
  --appimage-extract-and-run \
  --appdir "$APPDIR" \
  --desktop-file "packaging/$APPID.desktop" \
  --icon-file "packaging/aquarium.png" \
  --plugin gtk \
  --output appimage

echo ""
# appimagetool nutzt den über LDAI_OUTPUT gesetzten Namen ggf. nicht zuverlässig:
if [ -f "$APP.AppImage" ] && [ ! -f "$APP-$TAG.AppImage" ]; then
  mv "$APP.AppImage" "$APP-$TAG.AppImage"
fi
echo "Fertig: $APP-$TAG.AppImage (Versionsinfo $VERSION, Update-Kanal: $LDAI_UPDATE_INFORMATION)"
