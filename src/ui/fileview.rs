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
