use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{Align, CellRendererText, ListStore, Orientation, ScrolledWindow, TreeModelFilter, TreeView, TreeViewColumn};


/// Handle auf alle Teile der Dateiansicht (root + Modelle + Suche).
/// Einige Felder werden nur von den Tests gelesen.
pub struct FileView {
    pub root: gtk::Box,
    #[allow(dead_code)]
    pub store: ListStore,
    #[allow(dead_code)]
    pub filter_model: TreeModelFilter,
    #[allow(dead_code)]
    pub tree: TreeView,
    pub search_bar: gtk::SearchBar,
    #[allow(dead_code)]
    pub search_entry: gtk::SearchEntry,
}

impl FileView {
    /// Suchbegriff setzen (für Tests und künftige Aktionen).
    #[allow(dead_code)]
    pub fn set_search_query(&self, text: &str) {
        self.search_entry.set_text(text);
        self.filter_model.refilter();
    }
}

/// Baut die Dateiansicht mit Live-Suchfilter (Flux-Stil: Eintippen filtert).
pub fn build_fileview_full() -> FileView {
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

    // Suche: Entry zuerst – der Filter liest den Entry-Text direkt
    // (keine geteilte Query-Rc, keine Sync-Probleme)
    let search_entry = gtk::SearchEntry::new();
    let entry_for_filter = search_entry.clone();

    // Live-Filter: TreeView zeigt das gefilterte Modell
    let filter_model = TreeModelFilter::new(&store, None);
    filter_model.set_visible_func(move |model, iter| {
        let needle = entry_for_filter.text().to_lowercase();
        if needle.is_empty() {
            return true;
        }
        let name = model
            .get_value(iter, 0)
            .get::<String>()
            .unwrap_or_default()
            .to_lowercase();
        name.contains(&needle)
    });

    let tree = TreeView::new();
    tree.set_model(Some(&filter_model));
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

    // SearchBar um das (oben erzeugte) Entry – Eintippen irgendwo aktiviert
    // die Leiste (key capture kommt von main.rs), Strg+F öffnet sie
    let search_bar = gtk::SearchBar::new();
    search_bar.set_child(Some(&search_entry));
    search_bar.set_widget_name("searchbar");
    search_bar.connect_entry(&search_entry);
    let filter_for_entry = filter_model.clone();
    search_entry.connect_search_changed(move |_| {
        filter_for_entry.refilter();
    });
    // Beim Schließen (Escape) Filter zurücksetzen
    let search_entry_close = search_entry.clone();
    search_bar.connect_notify_local(Some("search-mode-enabled"), move |bar, _| {
        if !bar.property::<bool>("search-mode-enabled") {
            search_entry_close.set_text("");
        }
    });
    col.append(&search_bar);
    col.append(&scroll);

    FileView {
        root: col,
        store,
        filter_model,
        tree,
        search_bar,
        search_entry,
    }
}

// ============================================================
// Dateisystem-Helfer (pub, damit Unit-Tests sie prüfen können)
// ============================================================

/// Benennt einen Eintrag im selben Verzeichnis um.
/// Fehler: leerer Name oder Ziel existiert bereits.
pub fn rename_entry(old: &std::path::Path, new_name: &str) -> std::io::Result<std::path::PathBuf> {
    if new_name.trim().is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "leerer Name",
        ));
    }
    let new = old.with_file_name(new_name);
    if new == old {
        return Ok(new); // Name unverändert
    }
    if new.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "Ziel existiert bereits",
        ));
    }
    std::fs::rename(old, &new)?;
    Ok(new)
}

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
        let fv = build_fileview_full();

        assert_eq!(fv.root.widget_name().as_str(), "fileview");
        assert_eq!(fv.tree.widget_name().as_str(), "fileview_tree");
        assert!(fv.tree.model().is_some(), "TreeView braucht ein Datenmodell");
        assert!(
            fv.tree.model().and_downcast::<TreeModelFilter>().is_some(),
            "TreeView zeigt das gefilterte Modell"
        );
    }

    #[gtk::test]
    fn treeview_hat_drei_spalten() {

        let fv = build_fileview_full();

        let columns = fv.tree.columns();
        assert_eq!(columns.len(), 3);
        let titles: Vec<String> = columns
            .iter()
            .map(|c| c.title().to_string())
            .collect();
        assert_eq!(titles, ERWARTETE_SPALTEN);
    }

    #[gtk::test]
    fn baum_modell_ist_initial_leer() {
        let fv = build_fileview_full();

        assert_eq!(
            fv.filter_model.iter_n_children(None),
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
        let fv = build_fileview_full();
        let expected_total = populate_store(&fv.store, Path::new(&tmp), false);
        assert_eq!(expected_total, 4);
        assert_eq!(fv.store.iter_n_children(None), 4);
        // Ohne Suchbegriff zeigt der Filter alles
        assert_eq!(count_visible(&fv.filter_model), 4);

        // Flux-Stil: Eintippen filtert live (set_search_query = programmatisch)
        fv.set_search_query("png");
        assert_eq!(count_visible(&fv.filter_model), 1);
        fv.set_search_query("ORD"); // Groß-/Kleinschreibung egal
        assert_eq!(count_visible(&fv.filter_model), 1);
        fv.set_search_query("");
        assert_eq!(count_visible(&fv.filter_model), 4);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Zählt sichtbare Zeilen eines Filter-Modells per Iteration
    /// (iter_n_children zählt auf TreeModelFilter ungefiltert).
    fn count_visible(filter: &TreeModelFilter) -> usize {
        let mut count = 0;
        if let Some(iter) = filter.iter_children(None) {
            let mut it = iter;
            loop {
                count += 1;
                eprintln!("DBG row: {}", filter.get_value(&it, 0).get::<String>().unwrap_or_default());
                if !filter.iter_next(&mut it) {
                    break;
                }
            }
        }
        count
    }

    #[gtk::test]
    fn rename_entry_valide_und_konfliktfaelle() {
        use crate::ui::fileview::rename_entry;
        use std::path::Path;

        let tmp = std::env::temp_dir().join(format!("aquarium-rename-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let alt = tmp.join("alt.txt");
        std::fs::write(&alt, "x").unwrap();

        // Umbenennen funktioniert
        let neu = rename_entry(Path::new(&alt), "neu.txt").expect("rename");
        assert!(neu.is_file());
        assert!(!alt.exists());

        // Konflikt: Ziel existiert
        let zweite = tmp.join("zweite.txt");
        std::fs::write(&zweite, "y").unwrap();
        assert!(rename_entry(Path::new(&zweite), "neu.txt").is_err());

        // Leerer Name
        assert!(rename_entry(Path::new(&zweite), "").is_err());

        // Unveränderter Name ist kein Fehler
        assert!(rename_entry(Path::new(&zweite), "zweite.txt").is_ok());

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
        let fv = build_fileview_full();
        let tree = &fv.tree;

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
