use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{Align, CellRendererText, ListStore, Orientation, ScrolledWindow, TreeView, TreeViewColumn};

pub fn build_fileview() -> gtk::Box {
    let col = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(0)
        .halign(Align::Fill)
        .valign(Align::Fill)
        .hexpand(true)
        .vexpand(true)
        .build();
    col.set_widget_name("fileview");

    let scroll = ScrolledWindow::new();
    scroll.set_widget_name("fileview_scroll");
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);
    scroll.set_hscrollbar_policy(gtk::PolicyType::Automatic);
    scroll.set_vscrollbar_policy(gtk::PolicyType::Automatic);

    let store = ListStore::new(&[glib::Type::STRING, glib::Type::STRING, glib::Type::STRING]);
    // Wird von populate_store mit dem tatsächlichen Verzeichnisinhalt gefüllt
    // (siehe main.rs::navigate)

    let tree = TreeView::new();
    tree.set_model(Some(&store));
    tree.set_widget_name("fileview_tree");
    tree.set_headers_visible(true);
    tree.set_activate_on_single_click(false);
    tree.set_rubber_banding(true);
    tree.set_enable_search(true);
    tree.set_search_column(0);

    let cols = [("Name", 0, 260), ("Typ", 1, 120), ("Größe", 2, 100)];

    for (title, model_col, width) in cols {
        let renderer = CellRendererText::new();
        let column = TreeViewColumn::new();
        column.set_title(title);
        column.pack_start(&renderer, true);
        column.add_attribute(&renderer, "text", model_col as i32);
        column.set_resizable(true);
        column.set_min_width(width);
        tree.append_column(&column);
    }

    scroll.set_child(Some(&tree));
    col.append(&scroll);

    col
}

// ============================================================
// Dateisystem-Helfer (pub, damit Unit-Tests sie prüfen können)
// ============================================================

/// Formatiert Bytes deutsch: 512 B, 12 KB, 2,4 MB …
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let scaled = (value * 10.0).round() as u64;
    let whole = scaled / 10;
    let frac = scaled % 10;
    if frac == 0 {
        format!("{whole} {}", UNITS[unit])
    } else {
        format!("{whole},{frac} {}", UNITS[unit])
    }
}

/// Typ-Anzeige für einen Eintrag (Ordner/Bild/Textdokument/…)
pub fn entry_kind(is_dir: bool, name: &str) -> String {
    if is_dir {
        return "Ordner".to_string();
    }
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    let kind = match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" => "Bild",
        "txt" | "md" | "rst" | "log" | "csv" | "json" | "toml" | "ini" | "conf" => "Textdokument",
        "mp4" | "mkv" | "avi" | "mov" | "webm" => "Video",
        "mp3" | "flac" | "wav" | "ogg" | "m4a" | "opus" => "Musik",
        "pdf" => "PDF",
        "zip" | "tar" | "gz" | "xz" | "zst" | "rar" | "7z" => "Archiv",
        "rs" | "py" | "js" | "ts" | "c" | "h" | "cpp" | "sh" | "html" | "css" => "Quellcode",
        _ => "Datei",
    };
    kind.to_string()
}

/// Liest ein Verzeichnis: Ordner zuerst, dann Dateien, jeweils alphabetisch
/// (Groß-/Kleinschreibung ignorieren). Versteckte Einträge („.“) nur bei
/// `show_hidden`. Zeilen: (Name, Typ, Größe).
pub fn read_dir_entries(
    path: &std::path::Path,
    show_hidden: bool,
) -> std::io::Result<Vec<(String, String, String)>> {
    let mut dirs: Vec<(String, String, String)> = Vec::new();
    let mut files: Vec<(String, String, String)> = Vec::new();

    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') && !show_hidden {
            continue;
        }
        let md = entry.metadata()?;
        let is_dir = md.is_dir();
        let kind = entry_kind(is_dir, &name);
        let size = if is_dir {
            "—".to_string()
        } else {
            format_size(md.len())
        };
        if is_dir {
            dirs.push((name, kind, size));
        } else {
            files.push((name, kind, size));
        }
    }

    let by_name = |a: &(String, String, String), b: &(String, String, String)| {
        a.0.to_lowercase().cmp(&b.0.to_lowercase())
    };
    dirs.sort_by(by_name);
    files.sort_by(by_name);
    dirs.extend(files);
    Ok(dirs)
}

/// Füllt das Modell mit dem Inhalt eines Verzeichnisses. Gibt die Zeilenzahl
/// zurück; bei Fehlern (z. B. keine Leserechte) bleibt das Modell leer.
pub fn populate_store(
    store: &ListStore,
    path: &std::path::Path,
    show_hidden: bool,
) -> usize {
    store.clear();
    let entries = read_dir_entries(path, show_hidden).unwrap_or_default();
    for (name, kind, size) in &entries {
        let iter = store.append();
        store.set(
            &iter,
            &[(0, name), (1, kind), (2, size)],
        );
    }
    entries.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ERWARTETE_SPALTEN: &[&str] = &["Name", "Typ", "Größe"];

    #[gtk::test]
    fn fileview_enthaelt_treeview_mit_modell() {

        let view = build_fileview();

        assert_eq!(view.widget_name().as_str(), "fileview");

        let scroll = view
            .first_child()
            .and_then(|c| c.downcast::<ScrolledWindow>().ok())
            .expect("ScrolledWindow fehlt");
        assert_eq!(scroll.widget_name().as_str(), "fileview_scroll");

        let tree = scroll
            .child()
            .and_then(|c| c.downcast::<TreeView>().ok())
            .expect("TreeView fehlt");
        assert_eq!(tree.widget_name().as_str(), "fileview_tree");
        assert!(
            tree.model().is_some(),
            "TreeView braucht ein Datenmodell"
        );
    }

    #[gtk::test]
    fn treeview_hat_drei_spalten() {

        let view = build_fileview();

        let tree = view
            .first_child()
            .and_then(|c| c.downcast::<ScrolledWindow>().ok())
            .and_then(|s| s.child())
            .and_then(|c| c.downcast::<TreeView>().ok())
            .expect("TreeView fehlt");

        let columns = tree.columns();
        assert_eq!(columns.len(), 3);
        let titles: Vec<String> = columns
            .iter()
            .map(|c| c.title().to_string())
            .collect();
        assert_eq!(titles, ERWARTETE_SPALTEN);
    }

    #[gtk::test]
    fn baum_modell_ist_initial_leer() {
        let view = build_fileview();

        let tree = view
            .first_child()
            .and_then(|c| c.downcast::<ScrolledWindow>().ok())
            .and_then(|s| s.child())
            .and_then(|c| c.downcast::<TreeView>().ok())
            .expect("TreeView fehlt");
        let model = tree.model().expect("kein Modell gesetzt");

        assert_eq!(
            model.iter_n_children(None),
            0,
            "beim Start sollte kein Demo-Inhalt geladen sein – navigate füllt das Modell"
        );
    }

    #[gtk::test]
    fn populate_store_liest_verzeichnis_ordner_erst() {
        use crate::ui::fileview::{populate_store, read_dir_entries};
        use std::path::Path;

        // Temporäres Verzeichnis mit gemischtem Inhalt
        let tmp = std::env::temp_dir().join(format!("aquarium-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("Unterordner")).unwrap();
        std::fs::write(tmp.join("README.md"), "hallo").unwrap();
        std::fs::write(tmp.join("foto.png"), vec![0u8; 2048]).unwrap();
        std::fs::write(tmp.join("alpha.txt"), "abc").unwrap();

        // Pure Logik: Ordner zuerst, dann Dateien alphabetisch
        let entries = read_dir_entries(Path::new(&tmp), false).expect("read_dir");
        let names: Vec<&str> = entries.iter().map(|(n, _, _)| n.as_str()).collect();
        assert_eq!(
            names,
            vec!["Unterordner", "alpha.txt", "foto.png", "README.md"]
        );
        // Versteckte Dateien nur mit show_hidden
        assert_eq!(read_dir_entries(Path::new(&tmp), false).unwrap().len(), 4);
        std::fs::write(tmp.join(".versteckt.txt"), "x").unwrap();
        let mit_hidden = read_dir_entries(Path::new(&tmp), true).unwrap();
        assert_eq!(mit_hidden.len(), 5);
        assert!(mit_hidden.iter().any(|(n, _, _)| n == ".versteckt.txt"));
        // Aber standardmäßig ausgeblendet
        assert_eq!(read_dir_entries(Path::new(&tmp), false).unwrap().len(), 4);
        assert_eq!(entries[0].1, "Ordner");
        assert_eq!(entries[0].2, "—");
        assert_eq!(entries[1].1, "Textdokument");
        assert_eq!(entries[2].1, "Bild");
        assert_eq!(entries[2].2, "2 KB");

        // populate_store füllt das Modell des Fileview-Baums
        let view = build_fileview();
        let tree = view
            .first_child()
            .and_then(|c| c.downcast::<ScrolledWindow>().ok())
            .and_then(|s| s.child())
            .and_then(|c| c.downcast::<TreeView>().ok())
            .expect("TreeView fehlt");
        let model = tree.model().and_downcast::<ListStore>().expect("ListStore");
        assert_eq!(populate_store(&model, Path::new(&tmp), false), 4);
        assert_eq!(model.iter_n_children(None), 4);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[gtk::test]
    fn format_size_und_entry_kind() {
        use crate::ui::fileview::{entry_kind, format_size};
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(12 * 1024), "12 KB");
        assert_eq!(format_size(2516582), "2,4 MB");
        assert_eq!(format_size(3 * 1024 * 1024 * 1024), "3 GB");
        assert_eq!(entry_kind(true, "egal"), "Ordner");
        assert_eq!(entry_kind(false, "foto.png"), "Bild");
        assert_eq!(entry_kind(false, "README.md"), "Textdokument");
        assert_eq!(entry_kind(false, "video.mp4"), "Video");
        assert_eq!(entry_kind(false, "song.flac"), "Musik");
        assert_eq!(entry_kind(false, "archiv.zip"), "Archiv");
        assert_eq!(entry_kind(false, "unbekannt.xyz"), "Datei");
    }

    #[gtk::test]
    fn treeview_aktiviert_einstellungen_fuer_explorer_verhalten() {

        let view = build_fileview();

        let tree = view
            .first_child()
            .and_then(|c| c.downcast::<ScrolledWindow>().ok())
            .and_then(|s| s.child())
            .and_then(|c| c.downcast::<TreeView>().ok())
            .expect("TreeView fehlt");

        assert!(
            tree.is_headers_visible(),
            "Spaltenüberschriften sollen sichtbar sein"
        );
        assert!(
            !tree.property::<bool>("activate-on-single-click"),
            "Ordner öffnen soll Doppeltklick brauchen"
        );
        assert!(tree.is_rubber_banding());
        #[allow(deprecated)]
        {
            assert_eq!(
                tree.search_column(),
                0,
                "Suche läuft über die Namens-Spalte"
            );
        }
    }
}
