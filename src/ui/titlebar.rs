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

#[cfg(test)]
mod tests {
    use super::*;

    /// Zählt die Kinder eines Widgets über first_child/next_child.
    fn child_count(widget: &impl IsA<gtk::Widget>) -> usize {
        let mut count = 0;
        let mut child = widget.first_child();
        while let Some(c) = child {
            count += 1;
            child = c.next_sibling();
        }
        count
    }

    #[gtk::test]
    fn titlebar_hat_widget_name_und_fuenf_kinder() {
        let bar = build_titlebar();

        assert_eq!(bar.widget_name().as_str(), "titlebar");
        assert_eq!(bar.orientation(), gtk::Orientation::Horizontal);
        assert_eq!(child_count(&bar), 5, "Icon + Titel + 3 Fenster-Buttons");
    }

    #[gtk::test]
    fn titlebar_zeigt_titel_aquarium() {
        let bar = build_titlebar();

        let label = bar
            .first_child()
            .and_then(|c| c.next_sibling())
            .and_then(|c| c.downcast::<gtk::Label>().ok())
            .expect("zweites Kind sollte der Titel-Label sein");
        assert_eq!(label.text(), "aquarium");
        assert!(label.has_css_class("title"));
    }

    #[gtk::test]
    fn fenster_buttons_besitzen_namen_und_klasse() {
        let bar = build_titlebar();

        let mut buttons: Vec<gtk::Button> = Vec::new();
        let mut child = bar.first_child();
        while let Some(c) = child {
            child = c.next_sibling();
            if c.is::<gtk::Button>() {
                buttons.push(c.downcast::<gtk::Button>().unwrap());
            }
        }

        assert_eq!(buttons.len(), 3);
        let names: Vec<String> = buttons
            .iter()
            .map(|b| b.widget_name().to_string())
            .collect();
        assert_eq!(names, vec!["winmin", "winmax", "winclose"]);
        assert!(buttons.iter().all(|b| b.has_css_class("winbtn")));
    }
}
