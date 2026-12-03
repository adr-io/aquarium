#!/usr/bin/env bash
# Installiert kwin-effects-forceblur (taj-ny) – das KWin-Plugin mit echter
# Glas-Refraktion ("Light Glass"): Fenster bekommen Wassertropfen-Linsen,
# Lichtbrechung und Chromatik-Aberration, nicht nur Blur.
#
# BRAUCHT SUDO – bitte selbst ausführen:
#   ./packaging/install-forceblur.sh
#
# Getestet für Ubuntu/Debian-basierte Systeme (KDE Neon, Kubuntu).
# Arch: Paket "kwin-effects-forceblur" aus dem AUR.
set -euo pipefail

REPO=https://github.com/taj-ny/kwin-effects-forceblur
WORK=/tmp/kwin-effects-forceblur

echo "==> Abhängigkeiten installieren"
sudo apt-get install -y --no-install-recommends \
  git cmake g++ gettext extra-cmake-modules pkg-config \
  kwin-dev \
  qt6-base-dev qt6-declarative-dev \
  libkf6configwidgets-dev libkf6i18n-dev libkf6globalacceld-dev \
  libepoxy-dev

echo "==> Quellcode laden"
rm -rf "$WORK"
git clone --depth 1 "$REPO" "$WORK"
cd "$WORK"

echo "==> Bauen"
cmake -B build -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/usr
cmake --build build --parallel "$(nproc)"

echo "==> Installieren"
sudo cmake --install build

echo "==> KWin neu laden (Achtung: Session-Grafik startet kurz neu)"
sudo systemctl restart plasma-kwin_wayland.service 2>/dev/null \
  || kwin_wayland --replace &

cat <<'EOF'

Fertig! Jetzt aktivieren:

  1. Systemeinstellungen → Fenstermanagement → Desktop-Effekte
  2. Effekt "Force Blur" aktivieren
  3. In den Effekt-Optionen:
     - "Light Glass"-Modus einschalten (Refraktion/Linsen-Brechung)
     - Optional: nur bestimmte Apps bluren, z. B. Regex "aquarium"
     - Index of Refraction ~1.05–1.15, Tint leicht bläulich

Hinweis: aquarium funktioniert auch ohne dieses Plugin (nutzt den
KWin-Standard-Blur). ForceBlur liefert zusätzlich die echte
Wassertropfen-Refraktion.
EOF
