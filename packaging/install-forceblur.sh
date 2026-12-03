#!/usr/bin/env bash
# Installiert kwin-effects-forceblur ("Better Blur", taj-ny) – KWin-Effekt mit
# echter Glas-Refraktion (Linsen-Brechung) für transparente Fenster wie aquarium.
#
# BRAUCHT SUDO – bitte selbst ausführen:
#   ./packaging/install-forceblur.sh
#
# Arch: baut aus dem Quellcode (alternativ: AUR "kwin-effects-forceblur").
# Debian-basierte (KDE Neon/Kubuntu) werden ebenfalls unterstützt.
set -euo pipefail

REPO=https://github.com/taj-ny/kwin-effects-forceblur
WORK=/tmp/kwin-effects-forceblur

# Wayland- oder X11-KWin laufen? (Arch braucht unterschiedliche Pakete)
KWIN_KIND=kwin
if pgrep -x kwin_x11 >/dev/null 2>&1; then
  KWIN_KIND=kwin-x11
fi

if command -v pacman >/dev/null 2>&1; then
  echo "==> Arch: Abhängigkeiten installieren (KWin: $KWIN_KIND)"
  sudo pacman -S --needed base-devel git extra-cmake-modules qt6-tools "$KWIN_KIND"
  EXTRA=""
elif command -v apt-get >/dev/null 2>&1; then
  echo "==> Debian-basiert: Abhängigkeiten installieren"
  sudo apt-get install -y git cmake g++ extra-cmake-modules qt6-tools-dev \
    kwin-dev libkf6configwidgets-dev gettext libkf6crash-dev \
    libkf6globalaccel-dev libkf6kio-dev libkf6service-dev \
    libkf6notifications-dev libkf6kcmutils-dev libkdecorations3-dev \
    libxcb-composite0-dev libxcb-randr0-dev libxcb-shm0-dev
  EXTRA=""
else
  echo "Weder pacman noch apt-get gefunden – bitte Abhängigkeiten manuell installieren:"
  echo "  CMake, Extra CMake Modules, Qt6, KF6, KWin-Dev"
  exit 1
fi

echo "==> Quellcode laden"
rm -rf "$WORK"
git clone --depth 1 "$REPO" "$WORK"
cd "$WORK"

echo "==> Bauen"
cmake -B build -DCMAKE_INSTALL_PREFIX=/usr $EXTRA
cmake --build build --parallel "$(nproc)"

echo "==> Installieren"
sudo cmake --install build

cat <<'EOF'

Fertig installiert! Aktivieren ("Better Blur" ersetzt den Standard-Blur):

  1. Systemeinstellungen → Fenstermanagement → Desktop-Effekte
  2. Den normalen "Blur"-Effekt DEAKTIVIEREN (Konflikt!)
  3. "Better Blur" aktivieren
  4. In den Effekt-Optionen:
     - Falls nur aquarium geblurkt werden soll: "Force blur"-Fensterklassen
       auf `aquarium` setzen (sonst blurt er alle transparenten Fenster)
     - Refraction/Brechung aktivieren (Light-Glass-Optik), Brechungsindex
       ~1.05–1.15 für dezenten Wassertropfen-Look
  5. Aquarium-Fenster einmal schließen und neu öffnen.

Hinweis: aquarium funktioniert auch ohne dieses Plugin – dann kommt der
KWin-Standard-Blur zum Einsatz. Nach KWin-Updates (pacman -Syu) das Plugin
ggf. neu bauen, sonst verschwindet der Effekt.

AUR-Alternative (Arch):  yay -S kwin-effects-forceblur
EOF
