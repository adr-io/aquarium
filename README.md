# 🐠 aquarium

Ein kompakter GTK4-Datei-Explorer im **Liquid-Glass-Design** – fast komplett
durchsichtig, mit Frosted-Glass-Blur hinter dem Fenster (unter KDE Plasma via
KWin), Wassertropfen-Buttons und dunkler Edel-Optik. Geschrieben in Rust.

<p align="center">
  <img src="screenshots/aquarium-main.png" width="700" alt="aquarium – Liquid Glass Hauptfenster"/>
</p>

## Features

- **Liquid Glass UI**: transparente Glasscheiben, helle Rim-Light-Ränder,
  Specular-Highlights, runde Tropfen-Buttons
- **Echtes Frosted Glass**: unter KDE verwischt KWin den Desktop hinter dem
  Fenster (`_KDE_NET_WM_BLUR_BEHIND_REGION` wird beim Start automatisch gesetzt)
- **Sidebar** mit Orten (Startordner, Dokumente, Downloads, Bilder, Desktop,
  Videos, Musik)
- **Pfadleiste & Toolbar** mit Navigations-Buttons (Zurück/Vorwärts/Hoch/Home,
  Aktualisieren)
- **Detailansicht** (Name, Typ, Größe) mit Rubberband-Markierung und Suche

<p align="center">
  <img src="screenshots/aquarium-selection.png" width="700" alt="aquarium – ausgewählte Datei"/>
</p>

## Bauen

```bash
cargo build --release   # braucht GTK4-Entwicklungspakete (libgtk-4-dev)
./target/release/aquarium
```

## Tests

Die Widget-Tests laufen mit `#[gtk4::test]` (dedizierter GTK-Thread) und brauchen
eine grafische Session:

```bash
cargo test
```

## AppImage

```bash
./packaging/build-appimage.sh     # baut aquarium-x86_64.AppImage + .zsync
```

Fertige Builds gibt es auf der
[Releases-Seite](https://github.com/adr-io/aquarium/releases) – mit eingebetteter
Update-Info für [AppImageUpdate](https://github.com/AppImage/AppImageUpdate).
Details: [packaging/UPDATES.md](packaging/UPDATES.md).

## Hinweise

- Unter **KDE Wayland** aktiviert KWin den Blur automatisch für transparente
  Fenster; unter **X11/XWayland** setzt aquarium die Blur-Region selbst
  (`_KDE_NET_WM_BLUR_BEHIND_REGION`).
- Das Design lebt im CSS in [`src/ui/styles.rs`](src/ui/styles.rs).

### Noch mehr „Wassertropfen": echte Refraktion mit ForceBlur

Für die volle Liquid-Glass-Refraktion (Linsen-Brechung, Chromatik) gibt es das
Community-Plugin
[kwin-effects-forceblur](https://github.com/taj-ny/kwin-effects-forceblur)
(„Light Glass"-Modus). Es braucht Root-Rechte zum Installieren:

```bash
./packaging/install-forceblur.sh   # baut + installiert + erklärt die Einrichtung
```

aquarium funktioniert auch ohne – dann kommt der klassische KWin-Blur zum
Einsatz (siehe Screenshots oben).
