use gtk4 as gtk;
use gtk::prelude::*;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Kompakte Pfadleiste im Explorer-/Dolphin-Stil:
/// [Zurück] [Vorwärts] [Hoch] | Breadcrumbs (klickbar) | [Aktualisieren]
/// Die Pfad-Eingabe erscheint nur im Bearbeiten-Modus (Strg+L).
pub struct Pathbar {
    pub root: gtk::Box,
    pub back: gtk::Button,
    pub forward: gtk::Button,
    pub up: gtk::Button,
    pub refresh: gtk::Button,
    pub crumbs: gtk::Box,
    pub entry: gtk::Entry,
}

/// Kleiner Icon-Button in Explorer-Größe
fn nav_button(icon: &str, name: &str) -> gtk::Button {
    let img = gtk::Image::from_icon_name(icon);
    img.set_pixel_size(16);
    let btn = gtk::Button::builder().child(&img).build();
    btn.set_widget_name(name);
    btn.add_css_class("nav-btn");
    btn
}

pub fn build_pathbar_full() -> Pathbar {
    let root = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(4)
        .build();
    root.set_widget_name("pathbar-row");
    root.set_margin_start(8);
    root.set_margin_end(8);
    root.set_margin_top(4);
    root.set_margin_bottom(4);

    let back = nav_button("go-previous", "btn-back");
    let forward = nav_button("go-next", "btn-fwd");
    let up = nav_button("go-up", "btn-up");
    let refresh = nav_button("view-refresh", "btn-refresh");

    // Breadcrumbs (Dolphin/Explorer-Stil)
    let crumbs = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(2)
        .halign(gtk::Align::Start)
        .hexpand(true)
        .build();
    crumbs.set_widget_name("pathbar-crumbs");

    // Pfad-Eingabe – versteckt, bis der Bearbeiten-Modus aktiviert wird
    let entry = gtk::Entry::builder().placeholder_text("Ort").build();
    entry.set_widget_name("pathbar");
    entry.set_hexpand(true);
    entry.set_visible(false);
    entry.add_css_class("pathbar-entry");

    root.append(&back);
    root.append(&forward);
    root.append(&up);
    root.append(&crumbs);
    root.append(&entry);
    root.append(&refresh);

    Pathbar {
        root,
        back,
        forward,
        up,
        refresh,
        crumbs,
        entry,
    }
}

impl Pathbar {
    /// Bearbeiten-Modus: Entry statt Breadcrumbs zeigen
    #[allow(dead_code)] // von den Tests genutzt
    pub fn set_edit_mode(&self, edit: bool) {
        self.crumbs.set_visible(!edit);
        self.entry.set_visible(edit);
        if edit {
            self.entry.grab_focus();
        }
    }

    /// Breadcrumbs neu aufbauen; Klick auf ein Segment ruft `on_click` auf
    #[allow(dead_code)] // von den Tests genutzt
    pub fn set_crumbs(&self, path: &Path, on_click: &Rc<dyn Fn(PathBuf)>) {
        set_crumbs_on(&self.crumbs, path, on_click);
    }
}

/// Breadcrumbs in eine beliebige Box bauen (auch ohne Pathbar-Handle nutzbar)
pub fn set_crumbs_on(crumbs: &gtk::Box, path: &Path, on_click: &Rc<dyn Fn(PathBuf)>) {
    while let Some(c) = crumbs.first_child() {
        crumbs.remove(&c);
    }

    let mut prefix = PathBuf::new();
    let total = path.components().count();
    for (i, comp) in path.components().enumerate() {
        let last = i + 1 == total;
        prefix.push(comp.as_os_str());
        let label = if comp.as_os_str() == "/" {
            "/".to_string()
        } else {
            comp.as_os_str().to_string_lossy().into_owned()
        };

        if last {
            // Aktuelles Verzeichnis: hervorgehoben, nicht klickbar
            let lbl = gtk::Label::new(Some(&label));
            lbl.add_css_class("crumb-current");
            crumbs.append(&lbl);
        } else {
            let seg = prefix.clone();
            let btn = gtk::Button::new();
            btn.set_label(&label);
            btn.add_css_class("crumb");
            let on_click = on_click.clone();
            btn.connect_clicked(move |_| on_click(seg.clone()));
            crumbs.append(&btn);
            let sep = gtk::Label::new(Some("›"));
            sep.add_css_class("crumb-sep");
            crumbs.append(&sep);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use gtk::prelude::WidgetExt;

    #[gtk::test]
    fn pathbar_hat_kompakte_navigation() {
        let pb = build_pathbar_full();
        assert_eq!(pb.root.widget_name().as_str(), "pathbar-row");
        assert_eq!(pb.back.widget_name().as_str(), "btn-back");
        assert_eq!(pb.forward.widget_name().as_str(), "btn-fwd");
        assert_eq!(pb.up.widget_name().as_str(), "btn-up");
        assert_eq!(pb.refresh.widget_name().as_str(), "btn-refresh");
        // Entry ist erst im Bearbeiten-Modus sichtbar
        assert!(!gtk::prelude::WidgetExt::is_visible(&pb.entry));
        assert!(gtk::prelude::WidgetExt::is_visible(&pb.crumbs));
    }

    #[gtk::test]
    fn breadcrumbs_werden_gebaut_und_sind_klickbar() {
        let pb = build_pathbar_full();
        let clicked = Rc::new(RefCell::new(None::<PathBuf>));
        let clicked_c = clicked.clone();
        let on_click: Rc<dyn Fn(PathBuf)> =
            Rc::new(move |p| *clicked_c.borrow_mut() = Some(p));

        pb.set_crumbs(Path::new("/home/jonas"), &on_click);

        // "/"-Button, ›, "home"-Button, ›, "jonas"-Label
        let mut names = Vec::new();
        let mut child = pb.crumbs.first_child();
        while let Some(c) = child {
            if let Ok(b) = c.clone().downcast::<gtk::Button>() {
                names.push(b.label().unwrap_or_default());
            } else if let Ok(l) = c.clone().downcast::<gtk::Label>() {
                names.push(l.text());
            }
            child = c.next_sibling();
        }
        assert_eq!(names, vec!["/", "›", "home", "›", "jonas"]);

        // Klick auf "/" navigiert zum Wurzel-Pfad
        let first = pb.crumbs.first_child().unwrap();
        let btn = first.downcast::<gtk::Button>().unwrap();
        btn.emit_clicked();
        assert_eq!(clicked.borrow().as_ref(), Some(&PathBuf::from("/")));
    }
}
