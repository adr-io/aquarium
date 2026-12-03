use gtk4 as gtk;
use gtk::prelude::*;

pub fn build_titlebar() -> gtk::Box {
    let bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .margin_top(4)
        .margin_bottom(4)
        .margin_start(12)
        .margin_end(8)
        .halign(gtk::Align::Fill)
        .valign(gtk::Align::Start)
        .hexpand(true)
        .build();
    bar.set_widget_name("titlebar");

    let icon = gtk::Image::from_icon_name("org.kde.dolphin");
    icon.set_pixel_size(20);
    let title = gtk::Label::new(Some("aquarium"));
    title.add_css_class("title");
    title.set_halign(gtk::Align::Start);
    title.set_hexpand(true);

    let make_btn = |label: &str, name: &str| {
        let lbl = gtk::Label::new(Some(label));
        let btn = gtk::Button::builder()
            .child(&lbl)
            .halign(gtk::Align::End)
            .build();
        btn.add_css_class("winbtn");
        btn.set_widget_name(name);
        btn
    };

    let btn_min = make_btn("−", "winmin");
    let btn_max = make_btn("□", "winmax");
    let btn_close = make_btn("×", "winclose");

    bar.append(&icon);
    bar.append(&title);
    bar.append(&btn_min);
    bar.append(&btn_max);
    bar.append(&btn_close);

    bar
}
