use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{
    Align, Box as GtkBox, CellRendererText, ListStore, Orientation, ScrolledWindow, TreeIter,
    TreeView, TreeViewColumn,
};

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

    for (name, kind, size) in [
        ("Dokumente", "Ordner", "—"),
        ("Bilder", "Ordner", "—"),
        ("Projekt-Alpha", "Ordner", "—"),
        ("README.md", "Textdokument", "12 KB"),
        ("Foto.png", "Bild", "2,4 MB"),
        ("Musik", "Ordner", "—"),
        ("Videos", "Ordner", "—"),
    ] {
        let iter = store.append();
        store.set(
            &iter,
            &[
                (0, &name.to_string()),
                (1, &kind.to_string()),
                (2, &size.to_string()),
            ],
        );
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    const ERWARTETE_EINTRAEGE: &[(&str, &str, &str)] = &[
        ("Dokumente", "Ordner", "—"),
        ("Bilder", "Ordner", "—"),
        ("Projekt-Alpha", "Ordner", "—"),
        ("README.md", "Textdokument", "12 KB"),
        ("Foto.png", "Bild", "2,4 MB"),
        ("Musik", "Ordner", "—"),
        ("Videos", "Ordner", "—"),
    ];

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
        assert_eq!(titles, vec!["Name", "Typ", "Größe"]);
    }

    #[gtk::test]
    fn modell_enthaelt_alle_beispieldateien() {

        let view = build_fileview();

        let tree = view
            .first_child()
            .and_then(|c| c.downcast::<ScrolledWindow>().ok())
            .and_then(|s| s.child())
            .and_then(|c| c.downcast::<TreeView>().ok())
            .expect("TreeView fehlt");
        let model = tree.model().expect("kein Modell gesetzt");

        assert_eq!(
            model.iter_n_children(None) as usize,
            ERWARTETE_EINTRAEGE.len()
        );

        model
            .foreach(|_, path, iter| {
                let _ = path;
                let name = model.get_value(iter, 0).get::<String>().unwrap();
                let typ = model.get_value(iter, 1).get::<String>().unwrap();
                let size = model.get_value(iter, 2).get::<String>().unwrap();
                let gefunden = ERWARTETE_EINTRAEGE
                    .iter()
                    .any(|(n, t, s)| *n == name && *t == typ && *s == size);
                assert!(
                    gefunden,
                    "Unerwarteter Eintrag: ({name}, {typ}, {size})"
                );
                true
            });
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
