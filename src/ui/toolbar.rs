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
    fn toolbar_hat_widget_name_und_fuenf_buttons() {

        let bar = build_toolbar();

        assert_eq!(bar.widget_name().as_str(), "toolbar");
        let buttons = children(&bar)
            .iter()
            .filter_map(|w| w.downcast_ref::<gtk::Button>().cloned())
            .collect::<Vec<_>>();
        assert_eq!(buttons.len(), 5);
    }

    #[gtk::test]
    fn toolbar_buttons_besitzen_erwartete_namen() {

        let bar = build_toolbar();

        let names: Vec<String> = children(&bar)
            .iter()
            .filter_map(|w| w.downcast_ref::<gtk::Button>().map(|b| b.widget_name().to_string()))
            .collect();
        assert_eq!(
            names,
            vec!["tb-back", "tb-fwd", "tb-up", "tb-home", "tb-refresh"]
        );
    }

    #[gtk::test]
    fn toolbar_buttons_besitzen_klasse_und_icon() {

        let bar = build_toolbar();

        let icons = ["go-previous", "go-next", "go-up", "go-home", "view-refresh"];
        let buttons: Vec<gtk::Button> = children(&bar)
            .iter()
            .filter_map(|w| w.downcast_ref::<gtk::Button>().cloned())
            .collect();

        for (i, btn) in buttons.iter().enumerate() {
            assert!(btn.has_css_class("toolbar-btn"));
            // Jeder Button enthält als Kind ein Icon mit erwartetem Namen
            let icon = btn.child().and_then(|c| c.downcast::<gtk::Image>().ok());
            assert_eq!(
                icon.map(|img| img.icon_name().map(|n| n.to_string())).flatten(),
                Some(icons[i].to_string()),
                "Button an Position {} hat das falsche Icon",
                i
            );
        }
    }
}
