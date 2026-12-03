use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, Image, Label, ListBox, ListBoxRow, Orientation, ScrolledWindow};

pub const PLACES: &[(&str, &str)] = &[
    ("Startordner", "user-home"),
    ("Dokumente", "folder-documents"),
    ("Downloads", "folder-downloads"),
    ("Bilder", "folder-pictures"),
    ("Desktop", "user-desktop"),
    ("Videos", "folder-videos"),
    ("Musik", "folder-music"),
];

pub fn build_sidebar() -> gtk::Box {
    let col = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(0)
        .halign(Align::Fill)
        .valign(Align::Fill)
        .hexpand(false)
        .vexpand(true)
        .build();
    col.set_widget_name("sidebar");
    col.set_size_request(250, -1);

    let label = Label::new(Some("Orte"));
    label.add_css_class("sidebar-header");
    label.set_widget_name("sidebar-header");
    label.set_halign(Align::Start);
    label.set_margin_start(14);
    label.set_margin_top(6);
    label.set_margin_bottom(10);
    col.append(&label);

    let list = ListBox::new();
    list.set_widget_name("places-list");
    list.set_selection_mode(gtk::SelectionMode::Single);
    list.add_css_class("places-list");

    for (name, icon) in PLACES.iter() {
        let row = ListBoxRow::new();
        row.set_selectable(true);
        row.add_css_class("place-row");

        let row_box = GtkBox::builder()
            .orientation(Orientation::Horizontal)
            .spacing(10)
            .halign(Align::Fill)
            .hexpand(true)
            .build();
        row_box.set_margin_start(10);
        row_box.set_margin_end(10);
        row_box.set_margin_top(4);
        row_box.set_margin_bottom(4);

        let img = Image::from_icon_name(icon);
        img.set_pixel_size(18);
        let txt = Label::new(Some(*name));
        txt.add_css_class("place-label");
        txt.set_halign(Align::Start);
        txt.set_hexpand(true);

        row_box.append(&img);
        row_box.append(&txt);
        row.set_child(Some(&row_box));
        list.append(&row);
    }

    let scrolled = ScrolledWindow::new();
    scrolled.set_widget_name("sidebar-scroll");
    scrolled.set_child(Some(&list));
    scrolled.set_hscrollbar_policy(gtk::PolicyType::Never);
    scrolled.set_vexpand(true);
    scrolled.add_css_class("sidebar-scroll");

    col.append(&scrolled);
    col
}

#[cfg(test)]
mod tests {
    use super::*;

    const ERWARTETE_ORTE: &[&str] = &[
        "Startordner",
        "Dokumente",
        "Downloads",
        "Bilder",
        "Desktop",
        "Videos",
        "Musik",
    ];

    #[gtk::test]
    fn sidebar_hat_widget_name_und_mindestbreite() {

        let sidebar = build_sidebar();

        assert_eq!(sidebar.widget_name().as_str(), "sidebar");
        assert_eq!(sidebar.orientation(), Orientation::Vertical);
        let (width, _) = sidebar.size_request();
        assert_eq!(width, 250);
    }

    #[gtk::test]
    fn liste_enthaelt_alle_orte() {

        let sidebar = build_sidebar();

        // ScrolledWindow ist das zweite Kind der Sidebar
        let scrolled = sidebar
            .first_child()
            .and_then(|c| c.next_sibling())
            .and_then(|c| c.downcast::<ScrolledWindow>().ok())
            .expect("ScrolledWindow fehlt in der Sidebar");

        let list = scrolled
            .child()
            // ScrolledWindow packt das Kind automatisch in einen Viewport
            .and_then(|v| v.downcast::<gtk::Viewport>().ok())
            .and_then(|v| v.child())
            .and_then(|c| c.downcast::<ListBox>().ok())
            .expect("ListBox fehlt im ScrolledWindow");
        assert!(list.has_css_class("places-list"));
        assert_eq!(
            list.selection_mode(),
            gtk::SelectionMode::Single,
            "Orte sollten einzeln auswählbar sein"
        );

        let rows: Vec<ListBoxRow> = list
            .first_child()
            .and_then(|r| r.downcast::<ListBoxRow>().ok())
            .map(|first| {
                let mut rows = vec![first.clone()];
                let mut current = first;
                while let Some(next) = current
                    .next_sibling()
                    .and_then(|r| r.downcast::<ListBoxRow>().ok())
                {
                    rows.push(next.clone());
                    current = next;
                }
                rows
            })
            .unwrap_or_default();

        assert_eq!(rows.len(), ERWARTETE_ORTE.len());

        // Jede Zeile besteht aus (Icon, Label) – Label steht am Ende
        for (i, row) in rows.iter().enumerate() {
            assert!(row.is_selectable(), "Zeile {} muss auswählbar sein", i);
            assert!(row.has_css_class("place-row"));
            let row_box = row
                .child()
                .and_then(|c| c.downcast::<GtkBox>().ok())
                .expect("Zeile ohne inneren Container");
            let label = row_box
                .last_child()
                .and_then(|c| c.downcast::<Label>().ok())
                .expect("Zeile ohne Label");
            assert_eq!(
                label.text(),
                ERWARTETE_ORTE[i],
                "Zeile {} hat falschen Ort",
                i
            );
        }
    }

    #[gtk::test]
    fn header_zeigt_orte() {

        let sidebar = build_sidebar();

        let header = sidebar
            .first_child()
            .and_then(|c| c.downcast::<Label>().ok())
            .expect("Header-Label fehlt");
        assert_eq!(header.text(), "Orte");
        assert_eq!(header.widget_name().as_str(), "sidebar-header");
        assert!(header.has_css_class("sidebar-header"));
    }
}
