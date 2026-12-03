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

#[cfg(test)]
mod tests {
    use super::*;

    /// Sammelt alle Kinder eines Widgets als Vec.
    fn children(widget: &impl IsA<gtk::Widget>) -> Vec<gtk::Widget> {
        let mut result = Vec::new();
        let mut child = widget.first_child();
        while let Some(c) = child {
            result.push(c);
            child = result.last().unwrap().next_sibling();
        }
        result
    }

    #[gtk::test]
    fn pathbar_hat_widget_name_und_sechs_kinder() {
        let bar = build_pathbar();

        assert_eq!(bar.widget_name().as_str(), "pathbar-row");
        assert_eq!(
            children(&bar).len(),
            6,
            "4 Nav-Buttons + Separator + Pfad-Eingabe"
        );
    }

    #[gtk::test]
    fn nav_buttons_besitzen_namen_und_klasse() {
        let bar = build_pathbar();

        let expected = ["btn-back", "btn-fwd", "btn-up", "btn-home"];
        let buttons: Vec<String> = children(&bar)
            .iter()
            .filter_map(|w| w.downcast_ref::<gtk::Button>().map(|b| b.widget_name().to_string()))
            .collect();
        assert_eq!(buttons, expected);

        for widget in children(&bar) {
            if widget.downcast_ref::<gtk::Button>().is_some() {
                assert!(widget.has_css_class("nav-btn"));
            }
        }
    }

    #[gtk::test]
    fn pfad_eingabe_hat_placeholder() {
        let bar = build_pathbar();

        let entry = children(&bar)
            .iter()
            .find_map(|w| w.downcast_ref::<gtk::Entry>().cloned())
            .expect("Pfad-Eingabe fehlt");
        assert_eq!(entry.widget_name().as_str(), "pathbar");
        assert!(entry.has_css_class("pathbar-entry"));
        assert_eq!(entry.placeholder_text(), Some("Ort".into()));
        assert!(entry.hexpands());
    }
}
