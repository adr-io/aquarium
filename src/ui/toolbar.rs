use gtk4 as gtk;
use gtk::prelude::*;

pub fn build_toolbar() -> gtk::Box {
    let bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .halign(gtk::Align::Fill)
        .valign(gtk::Align::Start)
        .hexpand(true)
        .build();
    bar.set_widget_name("toolbar");
    bar.set_margin_start(8);
    bar.set_margin_end(8);
    bar.set_margin_top(4);
    bar.set_margin_bottom(8);

    let make_btn = |icon: &str, name: &str| {
        let btn = gtk::Button::builder()
            .child(&gtk::Image::from_icon_name(icon))
            .build();
        btn.add_css_class("toolbar-btn");
        btn.set_widget_name(name);
        btn
    };

    let back = make_btn("go-previous", "tb-back");
    let fwd = make_btn("go-next", "tb-fwd");
    let up = make_btn("go-up", "tb-up");
    let home = make_btn("go-home", "tb-home");
    let refresh = make_btn("view-refresh", "tb-refresh");

    bar.append(&back);
    bar.append(&fwd);
    bar.append(&up);
    bar.append(&home);
    bar.append(&refresh);

    bar
}
