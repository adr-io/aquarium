# Updates für das aquarium-AppImage

Das AppImage unterstützt automatische Updates über **AppImageUpdate**
(embedded Update-Information + zsync-Delta-Download).

## Wie es zusammenspielt

```
Cargo.toml (version = "1.0.1")
        │  git tag v1.0.1 && git push --tags
        ▼
GitHub-CI (.github/workflows/appimage.yml)
        │  baut + hängt ans Release "latest":
        │    aquarium-x86_64.AppImage          ← neues Voll-Image
        │    aquarium-x86_64.AppImage.zsync    ← Delta-Metadaten
        ▼
Nutzer: AppImageUpdate / appimageupdate
        │  liest eingebettete Info:
        │    gh-releases-zsync|adr-io|aquarium|latest|aquarium-x86_64.AppImage.zsync
        │  lädt nur geänderte Blöcke herunter (Delta) und ersetzt die Datei in-place
        ▼
~/Apps/aquarium-x86_64.AppImage  →  ist jetzt v1.0.1
```

## Regeln, damit Updates klappen

1. **Installiertes AppImage ohne Versionsnummer benennen**
   (`aquarium-x86_64.AppImage`) – der Updater ersetzt die Datei unter dem
   alten Namen. Die installierte Kopie in `~/Apps/` folgt bereits dieser
   Konvention; die versionierte Kopie (`aquarium-1.0.0-x86_64.AppImage`)
   existiert nur zusätzlich im GitHub-Release für Menschen.
2. **Jedes Release braucht das `.zsync`-Asset** – der CI-Workflow lädt beide
   Dateien automatisch hoch. Beim manuellen Release: beide anhängen!
3. **Der Release muss als „latest“ markiert sein** – `gh-releases-zsync`
   fragt das neueste Release ab (GitHub macht das automatisch).
4. **Updatereleases brauchen selbst keine zsync** – aber die erste
   updatable Version muss bereits mit Update-Info gebaut sein (ist sie).

## Updates auf dem eigenen Rechner ausführen

GUI (installiert unter `~/Apps/appimageupdate.AppImage`):

```bash
QT_QPA_PLATFORM=xcb ~/Apps/appimageupdate.AppImage
# → aquarium-x86_64.AppImage ins Fenster ziehen, "Update" klicken
```

(Das Qt-Tool braucht `QT_QPA_PLATFORM=xcb`, wenn Wayland-Qt-Plugins fehlen.)

CLI-Variante (klassischer AppImageUpdate-v1-Flow, sofern installiert):

```bash
appimageupdate ~/Apps/aquarium-x86_64.AppImage
```

## Updates lokal ohne GitHub testen

Für Tests ohne echtes Release kann das Update-Info-Format umgeschaltet
werden (z. B. auf einen lokalen Webserver):

```bash
# 1. Neue Version bauen (z. B. 1.0.1 in Cargo.toml), Zsync liegt daneben:
UPDINFO_RAW='zsync|http://localhost:8080/aquarium-x86_64.AppImage.zsync' \
  ./packaging/build-appimage.sh

# 2. Server im selben Verzeichnis starten:
python3 -m http.server 8080

# 3. Alte installierte Version updaten:
appimageupdate ~/Apps/aquarium-x86_64.AppImage
```

## Variablen im Build-Skript

| Variable | Bedeutung | Default |
|---|---|---|
| `UPDINFO_GH` | GitHub `owner\|repo` für den Update-Kanal | `adr-io\|aquarium` |
| `UPDINFO_RAW` | komplette Update-Info überschreibt `UPDINFO_GH` | – |
| `LDAI_OUTPUT` / `LDAI_UPDATE_INFORMATION` | linuxdeploy-Plugin (siehe CI) | gesetzt vom Skript |

Der eingebettete Update-Kanal eines AppImage lässt sich prüfen mit:

```bash
strings aquarium-x86_64.AppImage | grep gh-releases-zsync
```
