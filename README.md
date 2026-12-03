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
- **Menüleiste**: Datei (Neuer Ordner, Aktualisieren), Ansicht (Versteckte
  Dateien), Gehe zu, Hilfe – mit Tastenkürzeln (F5, Strg+N, Strg+H,
  Alt+Pfeile, Alt+Home)
- **Live-Suche (Flux-Stil)**: einfach eintippen, sobald das Fenster fokussiert
  ist – die Liste filtert sofort; Strg+F öffnet das Suchfeld, Escape leert es
- **Terminal (F4)**: öffnet Konsole/Alacritty im aktuellen Ordner
- **Dolphin-Aktionen**: Rechtsklick-Kontextmenü (Öffnen, Umbenennen F2,
  Papierkorb Entf, Neuer Ordner, Terminal), Statusleiste mit Zählung und
  Auswahlinfo, Backspace = übergeordneter Ordner, Umschalt+Entf löscht endgültig
- **Navigationshistorie**: Zurück/Vorwärts wie im Browser, Pfad-Eingabe mit
  `~`, relativen Pfaden und `..`
- **Sidebar** mit Orten (Startordner, Dokumente, Downloads, Bilder, Desktop,
  Videos, Musik)
- **Detailansicht** (Name, Typ, Größe) mit Rubberband-Markierung, Ordner zuerst,
  versteckte Dateien optional
- **Doppelklick**: Ordner öffnen, Dateien mit der Standard-App öffnen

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

### Noch mehr „Wassertropfen": echte Refraktion mit Better Blur

Für die volle Liquid-Glass-Refraktion (Linsen-Brechung) gibt es das
KWin-Plugin
[kwin-effects-forceblur](https://github.com/taj-ny/kwin-effects-forceblur)
(„Better Blur" – ersetzt den Standard-Blur und kann gezielt nur `aquarium`
bluren). Auf Arch wird es aus dem Quellcode gebaut:

```bash
./packaging/install-forceblur.sh   # pacman-Abhängigkeiten + Build + Anleitung
```

Danach in den Desktop-Effekten „Blur" aus- und „Better Blur" einschalten.
aquarium funktioniert auch ohne – dann kommt der KWin-Standard-Blur zum
Einsatz (siehe Screenshots oben). Nach `pacman -Syu` ggf. neu bauen.
