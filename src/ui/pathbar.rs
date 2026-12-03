use gtk4 as gtk;
use gtk::prelude::*;

pub fn build_pathbar() -> gtk::Box {
    let bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(4)
        .halign(gtk::Align::Fill)
        .valign(gtk::Align::Start)
        .hexpand(true)
        .build();
    bar.set_widget_name("pathbar-row");
    bar.set_margin_start(10);
    bar.set_margin_end(10);
    bar.set_margin_top(8);
    bar.set_margin_bottom(4);

    let back = gtk::Button::builder()
        .child(&gtk::Image::from_icon_name("go-previous"))
        .build();
    back.add_css_class("nav-btn");
    back.set_widget_name("btn-back");

    let fwd = gtk::Button::builder()
        .child(&gtk::Image::from_icon_name("go-next"))
        .build();
    fwd.add_css_class("nav-btn");
    fwd.set_widget_name("btn-fwd");

    let up = gtk::Button::builder()
        .child(&gtk::Image::from_icon_name("go-up"))
        .build();
    up.add_css_class("nav-btn");
    up.set_widget_name("btn-up");

    let home = gtk::Button::builder()
        .child(&gtk::Image::from_icon_name("go-home"))
        .build();
    home.add_css_class("nav-btn");
    home.set_widget_name("btn-home");

    let sep = gtk::Separator::new(gtk::Orientation::Vertical);
    sep.set_valign(gtk::Align::Fill);
    sep.set_hexpand(false);

    let path = gtk::Entry::builder()
        .placeholder_text("Ort")
        .hexpand(true)
        .build();
    path.set_widget_name("pathbar");
    path.add_css_class("pathbar-entry");

    bar.append(&back);
    bar.append(&fwd);
    bar.append(&up);
    bar.append(&home);
    bar.append(&sep);
    bar.append(&path);

    bar
}
