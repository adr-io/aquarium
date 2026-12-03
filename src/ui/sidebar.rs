use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, Image, Label, ListBox, ListBoxRow, Orientation, ScrolledWindow};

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
    list.set_selection_mode(gtk::SelectionMode::Single);
    list.add_css_class("places-list");

    let places: &[(&str, &str)] = &[
        ("Startordner", "user-home"),
        ("Dokumente", "folder-documents"),
        ("Downloads", "folder-downloads"),
        ("Bilder", "folder-pictures"),
        ("Desktop", "user-desktop"),
        ("Videos", "folder-videos"),
        ("Musik", "folder-music"),
    ];

    for (name, icon) in places.iter() {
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
    scrolled.set_child(Some(&list));
    scrolled.set_hscrollbar_policy(gtk::PolicyType::Never);
    scrolled.set_vexpand(true);
    scrolled.add_css_class("sidebar-scroll");

    col.append(&scrolled);
    col
}
