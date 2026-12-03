use gtk4 as gtk;
use gtk4::prelude::*;
use gtk::gio;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

mod ui;

use ui::styles::apply_liquid_glass_css;
use ui::{fileview, pathbar, sidebar};

// ============================================================
// Navigationshistorie (pure Logik, unit-testbar)
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq)]
struct NavHistory {
    entries: Vec<PathBuf>,
    index: usize,
}

impl NavHistory {
    fn new(start: PathBuf) -> Self {
        Self {
            entries: vec![start],
            index: 0,
        }
    }

    fn current(&self) -> &PathBuf {
        &self.entries[self.index]
    }

    /// Neue Position: wirft die Vorwärts-Historie weg (wie Browser-Tabs)
    fn navigate(&mut self, path: PathBuf) {
        self.entries.truncate(self.index + 1);
        self.entries.push(path);
        self.index += 1;
    }

    fn back(&mut self) -> Option<PathBuf> {
        if self.index == 0 {
            return None;
        }
        self.index -= 1;
        Some(self.entries[self.index].clone())
    }

    fn forward(&mut self) -> Option<PathBuf> {
        if self.index + 1 >= self.entries.len() {
            return None;
        }
        self.index += 1;
        Some(self.entries[self.index].clone())
    }

    /// Übergeordnetes Verzeichnis, falls vorhanden (nicht bei „/“)
    fn up(&self) -> Option<PathBuf> {
        self.current().parent().filter(|p| !p.as_os_str().is_empty()).map(PathBuf::from)
    }

    fn can_back(&self) -> bool {
        self.index > 0
    }

    fn can_forward(&self) -> bool {
        self.index + 1 < self.entries.len()
    }
}

fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/"))
}

/// Ort aus der Sidebar → Pfad; nicht vorhandene XDG-Ordner fallen auf HOME zurück
fn place_path(place: &str) -> PathBuf {
    let home = home_dir();
    let candidates: &[&str] = match place {
        "Dokumente" => &["Dokumente", "Documents"],
        "Downloads" => &["Downloads"],
        "Bilder" => &["Bilder", "Pictures"],
        "Desktop" => &["Desktop", "Arbeitsfläche"],
        "Videos" => &["Videos"],
        "Musik" => &["Musik", "Music"],
        _ => &[],
    };
    for dir in candidates {
        let p = home.join(dir);
        if p.is_dir() {
            return p;
        }
    }
    home
}

/// Pfad-Eingabe auflösen: „~“ → HOME, relative Pfade relativ zum aktuellen Pfad
fn expand_path(input: &str, current: &std::path::Path) -> Option<PathBuf> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut path = if trimmed.starts_with('~') {
        let rest = trimmed.strip_prefix('~').unwrap_or("");
        let rest = rest.strip_prefix('/').unwrap_or(rest);
        if rest.is_empty() {
            home_dir()
        } else {
            home_dir().join(rest)
        }
    } else if trimmed.starts_with('/') {
        PathBuf::from(trimmed)
    } else {
        current.join(trimmed)
    };
    path = clean_path(&path);
    if path.is_dir() {
        Some(path)
    } else {
        None
    }
}

/// „..“/„.“ auflösen ohne das Dateisystem zu berühren
fn clean_path(path: &PathBuf) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Widget per set_widget_name im Fenster-Baum suchen
fn find_widget_by_name(
    root: &impl IsA<gtk::Widget>,
    name: &str,
) -> Option<gtk::Widget> {    if root.widget_name().as_str() == name {
        return Some(root.clone().upcast());
    }
    let mut child = root.first_child();
    while let Some(c) = child {
        if let Some(found) = find_widget_by_name(&c, name) {
            return Some(found);
        }
        child = c.next_sibling();
    }
    None
}

fn find_button(window: &gtk::ApplicationWindow, name: &str) -> Option<gtk::Button> {
    find_widget_by_name(window, name)
        .and_then(|w| w.downcast::<gtk::Button>().ok())
}

/// Menüleiste mit echten Aktionen (unter der Gruppe „win“, die in
/// wire_actions an das Fenster gehängt wird).
fn build_menubar() -> gtk::Widget {
    let datei = gio::Menu::new();
    datei.append(Some("Neuer Ordner"), Some("win.new-folder"));
    datei.append(Some("Aktualisieren"), Some("win.refresh"));
    datei.append(Some("Suchen (Strg+F)"), Some("win.focus-search"));
    datei.append(Some("Beenden"), Some("win.quit"));

    let ansicht = gio::Menu::new();
    ansicht.append(Some("Versteckte Dateien"), Some("win.toggle-hidden"));

    let gehe = gio::Menu::new();
    gehe.append(Some("Startordner"), Some("win.go-home"));
    gehe.append(Some("Ort bearbeiten (Strg+L)"), Some("win.edit-location"));
    gehe.append(Some("Übergeordneter Ordner"), Some("win.go-up"));
    gehe.append(Some("Zurück"), Some("win.go-back"));
    gehe.append(Some("Vorwärts"), Some("win.go-forward"));
    gehe.append(Some("Terminal hier öffnen (F4)"), Some("win.terminal"));

    let hilfe = gio::Menu::new();
    hilfe.append(Some("Über aquarium"), Some("win.about"));

    let model = gio::Menu::new();
    model.append_submenu(Some("Datei"), &datei);
    model.append_submenu(Some("Ansicht"), &ansicht);
    model.append_submenu(Some("Gehe zu"), &gehe);
    model.append_submenu(Some("Hilfe"), &hilfe);

    let menubar = gtk::PopoverMenuBar::from_model(Some(&model));
    menubar.set_widget_name("menubar");
    menubar.upcast()
}

fn build_ui(app: &gtk::Application) -> gtk::ApplicationWindow {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("aquarium")
        .default_width(1200)
        .default_height(800)
        .build();

    apply_liquid_glass_css();

    // Root: Glass-Container
    let root = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(0)
        .build();

    // Custom title bar
    let title_bar = ui::titlebar::build_titlebar();
    root.append(&title_bar);

    // Menüleiste: Datei / Ansicht / Gehe zu / Hilfe (echte Aktionen)
    let menu_bar = build_menubar();
    root.append(&menu_bar);

    // Splitter: Sidebar | Main
    let splitter = gtk::Paned::builder()
        .orientation(gtk::Orientation::Horizontal)
        .wide_handle(true)
        .build();

    let sidebar = ui::sidebar::build_sidebar();
    let main_col = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(0)
        .build();

    let path_bar = ui::pathbar::build_pathbar_full();
    let file_view_full = ui::fileview::build_fileview_full();
    let file_view = file_view_full.root.clone();

    main_col.append(&path_bar.root);
    main_col.append(&file_view);

    splitter.set_start_child(Some(&sidebar));
    splitter.set_end_child(Some(&main_col));
    splitter.set_position(240);

    root.append(&splitter);

    // Statusleiste (Dolphin-Stil): Zählung + Auswahl-Info
    let statusbar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .build();
    statusbar.set_widget_name("statusbar");
    let status_label = gtk::Label::new(None);
    status_label.set_widget_name("statusbar-label");
    status_label.set_halign(gtk::Align::Start);
    statusbar.append(&status_label);
    root.append(&statusbar);

    window.set_child(Some(&root));
    // Wir haben eine eigene Titelleiste – keine Breeze-Deko von KWin
    window.set_decorated(false);
    window.present();

    wire_actions(app, &window, &file_view_full, &path_bar, &status_label);

    // Kurz nach dem Mapping: KWin-Frosted-Glass hinter dem Fenster aktivieren
    let win_for_blur = window.clone();
    glib::timeout_add_local_once(
        std::time::Duration::from_millis(120),
        move || {
            enable_kde_blur(&win_for_blur);
        },
    );

    window
}

/// Verdrahtet alle Steuerelemente: Fenster-Buttons, Navigation, Sidebar,
/// Pfad-Eingabe und Datei-Doppelklick.
fn wire_actions(
    app: &gtk::Application,
    window: &gtk::ApplicationWindow,
    file_view_full: &fileview::FileView,
    path_bar: &pathbar::Pathbar,
    status_label: &gtk::Label,
) {
    use fileview::populate_store;

    // --- Handles über den Widget-Baum suchen -----------------------------
    let filter_model = find_widget_by_name(window, "fileview_tree")
        .and_then(|w| w.downcast::<gtk::TreeView>().ok())
        .and_then(|t| t.model())
        .and_downcast::<gtk::TreeModelFilter>()
        .expect("Filter-Modell fehlt");
    let store = filter_model
        .model()
        .downcast::<gtk::ListStore>()
        .expect("ListStore fehlt");
    let places_list = find_widget_by_name(window, "places-list")
        .and_then(|w| w.downcast::<gtk::ListBox>().ok())
        .expect("Orte-Liste fehlt");

    // --- Navigationszustand ----------------------------------------------
    let nav = Rc::new(std::cell::RefCell::new(NavHistory::new(home_dir())));
    let show_hidden = Rc::new(std::cell::Cell::new(false));

    // navigate(): Historie erweitern und reload() aufrufen (late-bound,
    // damit reload die Breadcrumbs-Klicks auf navigate verdrahten kann)
    let reload_cell: Rc<std::cell::RefCell<Option<Rc<dyn Fn()>>>> =
        Rc::new(std::cell::RefCell::new(None));
    let nav_navigate = nav.clone();
    let reload_cell_navigate = reload_cell.clone();
    let navigate = Rc::new(move |path: PathBuf| {
        nav_navigate.borrow_mut().navigate(path);
        if let Some(reload_fn) = reload_cell_navigate.borrow().as_ref() {
            reload_fn();
        }
    });

    // reload(): Verzeichnis laden, Breadcrumbs + Pfadanzeige + Buttons + Status
    let nav_reload = nav.clone();
    let hidden_reload = show_hidden.clone();
    let entry_reload = path_bar.entry.clone();
    let crumbs_reload = path_bar.crumbs.clone();
    let pb_entry_reload = path_bar.entry.clone();    let back_reload = path_bar.back.clone();
    let fwd_reload = path_bar.forward.clone();
    let up_reload = path_bar.up.clone();
    let navigate_for_crumbs: Rc<dyn Fn(PathBuf)> = navigate.clone();
    let store_reload = store.clone();
    let status_reload = status_label.clone();
    let reload = Rc::new(move || {
        let current = nav_reload.borrow().current().clone();
        populate_store(&store_reload, &current, hidden_reload.get());
        entry_reload.set_text(&current.to_string_lossy());
        // Breadcrumbs (Klick → navigate; zyklische Rc-Kette ist bewusst
        // app-lebenslang wie die Widgets selbst)
        pathbar::set_crumbs_on(&crumbs_reload, &current, &navigate_for_crumbs);
        crumbs_reload.set_visible(true);
        pb_entry_reload.set_visible(false);
        // Statusleiste: Zählung (Dolphin-Stil)
        let entries = fileview::read_dir_entries(&current, hidden_reload.get()).unwrap_or_default();
        let dirs = entries.iter().filter(|(_, kind, _)| kind == "Ordner").count();
        status_reload.set_text(&format!("{} Ordner, {} Dateien", dirs, entries.len() - dirs));
        back_reload.set_sensitive(nav_reload.borrow().can_back());
        fwd_reload.set_sensitive(nav_reload.borrow().can_forward());
        up_reload.set_sensitive(nav_reload.borrow().up().is_some());
    });
    *reload_cell.borrow_mut() = Some(reload.clone());

    // --- Fenster-Buttons --------------------------------------------------
    let win_close = window.clone();
    if let Some(btn) = find_button(window, "winclose") {
        btn.connect_clicked(move |_| {
            win_close.destroy();
        });
    }
    if let Some(btn) = find_button(window, "winmin") {
        let win = window.clone();
        btn.connect_clicked(move |_| win.minimize());
    }
    if let Some(btn) = find_button(window, "winmax") {
        let win = window.clone();
        btn.connect_clicked(move |_| {
            if win.is_maximized() {
                win.unmaximize();
            } else {
                win.maximize();
            }
        });
    }

    // --- Auswahl → Statusleiste (Dolphin-Stil) -----------------------------
    let tree_sel = find_widget_by_name(window, "fileview_tree")
        .and_then(|w| w.downcast::<gtk::TreeView>().ok())
        .expect("TreeView fehlt");
    let status_sel = status_label.clone();
    let nav_sel = nav.clone();
    let hidden_sel = show_hidden.clone();
    tree_sel
        .selection()
        .connect_changed(move |selection| {
            let (paths, _model) = selection.selected_rows();
            let n = paths.len();
            if n == 0 {
                // Standardzählung wiederherstellen
                let current = nav_sel.borrow().current().clone();
                let entries =
                    fileview::read_dir_entries(&current, hidden_sel.get()).unwrap_or_default();
                let dirs = entries.iter().filter(|(_, k, _)| k == "Ordner").count();
                status_sel
                    .set_text(&format!("{} Ordner, {} Dateien", dirs, entries.len() - dirs));
            } else {
                status_sel.set_text(&format!("{} ausgewählt", n));
            }
        });

    // --- Kontextmenü (Rechtsklick) im TreeView ------------------------------
    let ctx_menu = gio::Menu::new();
    ctx_menu.append(Some("Öffnen"), Some("win.open-selected"));
    ctx_menu.append(Some("Umbenennen…"), Some("win.rename"));
    ctx_menu.append(Some("In Papierkorb verschieben"), Some("win.trash"));
    ctx_menu.append_section(None, &{
        let m = gio::Menu::new();
        m.append(Some("Neuer Ordner"), Some("win.new-folder"));
        m.append(Some("Terminal hier öffnen"), Some("win.terminal"));
        m.append(Some("Versteckte Dateien"), Some("win.toggle-hidden"));
        m
    });
    ctx_menu.append_section(None, &{
        let m = gio::Menu::new();
        m.append(Some("Aktualisieren"), Some("win.refresh"));
        m
    });

    let popover = gtk::PopoverMenu::from_model(Some(&ctx_menu));
    popover.set_parent(&tree_sel);

    let gesture = gtk::GestureClick::new();
    gesture.set_button(3);
    {
        let popover = popover.clone();
        gesture.connect_pressed(move |_, _n, x, y| {
            // Rechtsklick markiert die getroffene Zeile, falls eine getroffen wird
            let rect = gtk::gdk::Rectangle::new(
                x.round() as i32,
                y.round() as i32,
                1,
                1,
            );
            popover.set_pointing_to(Some(&rect));
            popover.popup();
        });
    }
    tree_sel.add_controller(gesture);

    let nav_back = nav.clone();
    let reload_back = reload.clone();
    let go_back: Rc<dyn Fn()> = Rc::new(move || {
        // Guard-Variante: borrow_mut() muss VOR reload() gedroppt sein,
        // sonst panikt die RefCell (reload leiht sich nav erneut aus).
        let previous = nav_back.borrow_mut().back();
        if previous.is_some() {
            reload_back();
        }
    });
    let nav_fwd = nav.clone();
    let reload_fwd = reload.clone();
    let go_forward: Rc<dyn Fn()> = Rc::new(move || {
        let next = nav_fwd.borrow_mut().forward();
        if next.is_some() {
            reload_fwd();
        }
    });
    let nav_up = nav.clone();
    let navigate_up = navigate.clone();
    let go_up: Rc<dyn Fn()> = Rc::new(move || {
        let parent = nav_up.borrow().up();
        if let Some(parent) = parent {
            navigate_up(parent);
        }
    });
    let reload_refresh = reload.clone();
    let go_refresh: Rc<dyn Fn()> = Rc::new(move || reload_refresh());

    // Kompakte Pfadleiste: Buttons direkt verdrahten
    path_bar.back.connect_clicked(move |_| go_back());
    path_bar.forward.connect_clicked(move |_| go_forward());
    path_bar.up.connect_clicked(move |_| go_up());
    path_bar.refresh.connect_clicked(move |_| go_refresh());

    // --- Pfad-Eingabe: Enter navigiert, Escape bricht ab -------------------
    {
        let nav_entry = nav.clone();
        let navigate_entry = navigate.clone();
        let pb_crumbs = path_bar.crumbs.clone();
        let pb_entry = path_bar.entry.clone();
        path_bar.entry.connect_activate(move |entry| {
            let current = nav_entry.borrow().current().clone();
            if let Some(path) = expand_path(&entry.text(), &current) {
                entry.set_text("");
                navigate_entry(path);
            }
            pb_crumbs.set_visible(true);
            pb_entry.set_visible(false);
        });
    }
    {
        // Escape im Entry → zurück zu den Breadcrumbs
        let key = gtk::EventControllerKey::new();
        let pb_crumbs = path_bar.crumbs.clone();
        let pb_entry = path_bar.entry.clone();
        key.connect_key_pressed(move |_, keyval, _code, _mod| {
            if keyval == gtk::gdk::Key::Escape {
                pb_crumbs.set_visible(true);
                pb_entry.set_visible(false);
                true.into()
            } else {
                false.into()
            }
        });
        path_bar.entry.add_controller(key);
    }


    // --- Sidebar: Ort anklicken navigiert ----------------------------------
    let navigate_places = navigate.clone();
    places_list.connect_row_activated(move |_list, row| {
        let index = row.index();
        if let Some((name, _icon)) = sidebar::PLACES.get(index as usize) {
            navigate_places(place_path(name));
        }
    });

    // --- Dateiansicht: Doppelklick öffnet/navigiert -------------------------
    let nav_tree = nav.clone();
    let navigate_tree = navigate.clone();
    if let Some(tree) = find_widget_by_name(window, "fileview_tree")
        .and_then(|w| w.downcast::<gtk::TreeView>().ok())
    {
        tree.connect_row_activated(move |tree, tree_path, _column| {
            let model = tree.model().expect("kein Modell");
            let Some(iter) = model.iter(tree_path) else {
                return;
            };
            let name = model
                .get_value(&iter, 0)
                .get::<String>()
                .unwrap_or_default();
            let target = nav_tree.borrow().current().join(&name);
            if target.is_dir() {
                navigate_tree(target);
            } else if target.exists() {
                // Datei mit der Standard-App öffnen
                let _ = std::process::Command::new("xdg-open").arg(&target).spawn();
            }
        });
    }

    // Startansicht: Home-Verzeichnis laden
    reload();

    // --- Aktionen für die Menüleiste + Tastenkürzel -----------------------
    let actions = gio::SimpleActionGroup::new();

    let a_new_folder = gio::SimpleAction::new("new-folder", None);
    let nav_nf = nav.clone();
    let reload_nf = reload.clone();
    a_new_folder.connect_activate(move |_, _| {
        let base = nav_nf.borrow().current().clone();
        let mut name = String::from("Neuer Ordner");
        let mut n = 2;
        while base.join(&name).exists() {
            name = format!("Neuer Ordner {n}");
            n += 1;
        }
        let _ = std::fs::create_dir(base.join(&name));
        reload_nf();
    });
    actions.add_action(&a_new_folder);

    let a_hidden = gio::SimpleAction::new_stateful("toggle-hidden", None, &false.to_variant());
    let hidden_toggle = show_hidden.clone();
    let reload_hidden = reload.clone();
    a_hidden.connect_change_state(move |_, state| {
        let on = state.and_then(|s| s.get::<bool>()).unwrap_or(false);
        hidden_toggle.set(on);
        reload_hidden();
    });
    actions.add_action(&a_hidden);

    let a_home = gio::SimpleAction::new("go-home", None);
    let navigate_home_action = navigate.clone();
    a_home.connect_activate(move |_, _| navigate_home_action(home_dir()));
    actions.add_action(&a_home);

    let a_up = gio::SimpleAction::new("go-up", None);
    let nav_up_action = nav.clone();
    let navigate_up_action = navigate.clone();
    a_up.connect_activate(move |_, _| {
        let parent = nav_up_action.borrow().up();
        if let Some(parent) = parent {
            navigate_up_action(parent);
        }
    });
    actions.add_action(&a_up);

    let a_back = gio::SimpleAction::new("go-back", None);
    let nav_back_action = nav.clone();
    let reload_back_action = reload.clone();
    a_back.connect_activate(move |_, _| {
        let previous = nav_back_action.borrow_mut().back();
        if previous.is_some() {
            reload_back_action();
        }
    });
    actions.add_action(&a_back);

    let a_forward = gio::SimpleAction::new("go-forward", None);
    let nav_fwd_action = nav.clone();
    let reload_fwd_action = reload.clone();
    a_forward.connect_activate(move |_, _| {
        let next = nav_fwd_action.borrow_mut().forward();
        if next.is_some() {
            reload_fwd_action();
        }
    });
    actions.add_action(&a_forward);

    let a_refresh = gio::SimpleAction::new("refresh", None);
    let reload_refresh_action = reload.clone();
    a_refresh.connect_activate(move |_, _| reload_refresh_action());
    actions.add_action(&a_refresh);

    let a_quit = gio::SimpleAction::new("quit", None);
    let win_quit = window.clone();
    a_quit.connect_activate(move |_, _| win_quit.destroy());
    actions.add_action(&a_quit);

    let a_about = gio::SimpleAction::new("about", None);
    a_about.connect_activate(|_, _| {
        let about = gtk::AboutDialog::new();
        about.set_program_name(Some("aquarium"));
        about.set_version(Some(env!("CARGO_PKG_VERSION")));
        about.set_comments(Some("Liquid-Glass-Dateimanager in Rust/GTK4"));
        about.set_logo_icon_name(Some("org.jonas.aquarium"));
        about.set_modal(true);
        about.show();
    });
    actions.add_action(&a_about);

    // --- Suche (Flux-Stil): Eintippen filtert, Strg+F fokussiert ------------
    let search_bar = file_view_full.search_bar.clone();
    search_bar.set_key_capture_widget(Some(window));

    let a_search = gio::SimpleAction::new("focus-search", None);
    let bar_search = search_bar.clone();
    a_search.connect_activate(move |_, _| {
        bar_search.set_search_mode(true);
        if let Some(entry) = bar_search.child() {
            let _ = entry.grab_focus();
        }
    });
    actions.add_action(&a_search);

    // --- Terminal hier öffnen (F4) -----------------------------------------
    let a_terminal = gio::SimpleAction::new("terminal", None);
    let nav_term = nav.clone();
    a_terminal.connect_activate(move |_, _| {
        let dir = nav_term.borrow().current().clone();
        if Command::new("konsole")
            .arg("--workdir")
            .arg(&dir)
            .spawn()
            .is_ok()
        {
            return;
        }
        if Command::new("alacritty")
            .arg("--working-directory")
            .arg(&dir)
            .spawn()
            .is_ok()
        {
            return;
        }
        if Command::new("x-terminal-emulator").current_dir(&dir).spawn().is_ok() {
            return;
        }
        let _ = Command::new("xterm").current_dir(&dir).spawn();
    });
    actions.add_action(&a_terminal);

    // Strg+L: Ort bearbeiten (Dolphin-Stil)
    let a_edit_location = gio::SimpleAction::new("edit-location", None);
    {
        let nav_edit = nav.clone();
        let pb_entry = path_bar.entry.clone();
        let pb_crumbs = path_bar.crumbs.clone();
        a_edit_location.connect_activate(move |_, _| {
            pb_crumbs.set_visible(false);
            pb_entry.set_visible(true);
            let current = nav_edit.borrow().current().clone();
            pb_entry.set_text(&current.to_string_lossy());
            pb_entry.select_region(0, pb_entry.text().len() as i32);
            pb_entry.grab_focus();
        });
    }
    actions.add_action(&a_edit_location);

    // --- Aktionen auf der Auswahl (Kontextmenü/Kürzel) ----------------------
    let sel_name = |tree: &gtk::TreeView| -> Option<String> {
        let (paths, model) = tree.selection().selected_rows();
        let first = paths.first()?;
        let iter = model.iter(first)?;
        model.get_value(&iter, 0).get::<String>().ok()
    };


    let a_open = gio::SimpleAction::new("open-selected", None);
    let nav_open = nav.clone();
    let navigate_open = navigate.clone();
    let tree_open = tree_sel.clone();
    a_open.connect_activate(move |_, _| {
        let Some(name) = sel_name(&tree_open) else {
            return;
        };
        let target = nav_open.borrow().current().join(&name);
        if target.is_dir() {
            navigate_open(target);
        } else if target.exists() {
            let _ = Command::new("xdg-open").arg(&target).spawn();
        }
    });
    actions.add_action(&a_open);

    let a_trash = gio::SimpleAction::new("trash", None);
    let nav_trash = nav.clone();
    let reload_trash = reload.clone();
    let tree_trash = tree_sel.clone();
    a_trash.connect_activate(move |_, _| {
        let dir = nav_trash.borrow().current().clone();
        let (paths, model) = tree_trash.selection().selected_rows();
        for path in &paths {
            let Some(iter) = model.iter(path) else {
                continue;
            };
            let name = model.get_value(&iter, 0).get::<String>().unwrap_or_default();
            let target = dir.join(&name);
            // Papierkorb über GIO (respektiert den System-Papierkorb)
            if let Err(e) = gio::File::for_path(&target).trash(None::<&gio::Cancellable>) {
                eprintln!("Papierkorb fehlgeschlagen für {name}: {e}");
            }
        }
        reload_trash();
    });
    actions.add_action(&a_trash);

    let a_delete = gio::SimpleAction::new("delete-permanent", None);
    let nav_delete = nav.clone();
    let reload_delete = reload.clone();
    let tree_delete = tree_sel.clone();
    a_delete.connect_activate(move |_, _| {
        let dir = nav_delete.borrow().current().clone();
        let (paths, model) = tree_delete.selection().selected_rows();
        for path in &paths {
            let Some(iter) = model.iter(path) else {
                continue;
            };
            let name = model.get_value(&iter, 0).get::<String>().unwrap_or_default();
            let target = dir.join(&name);
            let _ = if target.is_dir() {
                std::fs::remove_dir_all(&target)
            } else {
                std::fs::remove_file(&target)
            };
        }
        reload_delete();
    });
    actions.add_action(&a_delete);

    let a_rename = gio::SimpleAction::new("rename", None);
    let nav_rename = nav.clone();
    let reload_rename = reload.clone();
    let tree_rename = tree_sel.clone();
    let win_rename = window.clone();
    a_rename.connect_activate(move |_, _| {
        let Some(name) = sel_name(&tree_rename) else {
            return;
        };
        let dir = nav_rename.borrow().current().clone();
        let old = dir.join(&name);

        let dlg = gtk::Dialog::builder()
            .title("Umbenennen")
            .transient_for(&win_rename)
            .modal(true)
            .destroy_with_parent(true)
            .build();
        dlg.add_button("Abbrechen", gtk::ResponseType::Cancel);
        dlg.add_button("Umbenennen", gtk::ResponseType::Ok);
        dlg.set_default_response(gtk::ResponseType::Ok);

        let entry = gtk::Entry::new();
        entry.set_text(&name);
        // Basename (ohne Endung) vorauswählen – wie Dolphin
        if let Some(dot) = name.rfind('.').filter(|&i| i > 0) {
            entry.select_region(0, dot as i32);
        }
        entry.set_activates_default(true);
        dlg.content_area().set_spacing(12);
        dlg.content_area().append(&entry);

        {
            let dlg = dlg.clone();
            entry.connect_activate(move |_| {
                dlg.response(gtk::ResponseType::Ok);
            });
        }
        {
            let entry = entry.clone();
            let reload_dialog = reload_rename.clone();
            dlg.connect_response(move |dlg, resp| {
                if resp == gtk::ResponseType::Ok {
                    let new_name = entry.text().to_string();
                    if let Err(e) = fileview::rename_entry(&old, &new_name) {
                        eprintln!("Umbenennen fehlgeschlagen: {e}");
                    } else {
                        reload_dialog();
                    }
                }
                dlg.close();
            });
        }
        dlg.present();
    });
    actions.add_action(&a_rename);

    window.insert_action_group("win", Some(&actions));

    // Tastenkürzel (Strata-inspiriert, Dolphin-Kompatibel)
    app.set_accels_for_action("win.refresh", &["F5"]);
    app.set_accels_for_action("win.go-back", &["<Alt>Left"]);
    app.set_accels_for_action("win.go-forward", &["<Alt>Right"]);
    app.set_accels_for_action("win.go-up", &["<Alt>Up", "BackSpace"]);
    app.set_accels_for_action("win.go-home", &["<Alt>Home"]);
    app.set_accels_for_action("win.toggle-hidden", &["<Control>h"]);
    app.set_accels_for_action("win.new-folder", &["<Control><Shift>n", "<Control>n"]);
    app.set_accels_for_action("win.focus-search", &["<Control>f"]);
    app.set_accels_for_action("win.terminal", &["F4"]);
    app.set_accels_for_action("win.rename", &["F2"]);
    app.set_accels_for_action("win.trash", &["Delete"]);
    app.set_accels_for_action("win.delete-permanent", &["<Shift>Delete"]);
    app.set_accels_for_action("win.open-selected", &["<Control>o"]);
}

/// Bittet KWin (X11/XWayland), hinter das Fenster zu verwischen
/// (_KDE_NET_WM_BLUR_BEHIND_REGION). Unter Wayland direkt tut KWin das nur
/// für Clients, die das KDE-Blur-Protokoll sprechen – GTK tut das nicht,
/// deshalb lassen wir das Fenster transparent und versuchen den X11-Weg.
fn enable_kde_blur(window: &gtk::ApplicationWindow) {
    use std::process::Command;

    let pid = std::process::id();
    let Ok(list) = Command::new("xprop").args(["-root", "_NET_CLIENT_LIST"]).output() else {
        return; // kein xprop → kein KWin-Hack möglich
    };
    let text = String::from_utf8_lossy(&list.stdout);
    let Some(ids) = text.split('#').nth(1) else {
        return;
    };

    let (mut width, mut height) = (window.width(), window.height());
    if width == 0 {
        width = window.default_width();
    }
    if height == 0 {
        height = window.default_height();
    }

    for id in ids.split(',').map(str::trim) {
        if !id.starts_with("0x") {
            continue;
        }
        let Ok(out) = Command::new("xprop").args(["-id", id, "_NET_WM_PID"]).output() else {
            continue;
        };
        let pid_text = String::from_utf8_lossy(&out.stdout);
        let matches_pid = pid_text
            .split('=')
            .last()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .is_some_and(|p| p == pid);
        if !matches_pid {
            continue;
        }

        let _ = Command::new("xprop")
            .args([
                "-id", id,
                "-f", "_KDE_NET_WM_BLUR_BEHIND_REGION", "32c",
                "-set", "_KDE_NET_WM_BLUR_BEHIND_REGION",
                &format!("0, 0, {width}, {height}"),
            ])
            .output();
    }
}

fn main() {
    let app = gtk::Application::builder()
        .application_id("org.jonas.aquarium")
        .build();

    app.connect_activate(|app| {
        let _ = build_ui(app);
    });

    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigationshistorie_brause_vor_und_zurueck() {
        let mut nav = NavHistory::new(home_dir().join("a"));
        nav.navigate(home_dir().join("b"));
        nav.navigate(home_dir().join("c"));

        assert_eq!(nav.current(), &home_dir().join("c"));
        assert!(nav.can_back());
        assert!(!nav.can_forward());

        assert_eq!(nav.back(), Some(home_dir().join("b")));
        assert_eq!(nav.current(), &home_dir().join("b"));
        assert!(nav.can_forward());

        assert_eq!(nav.back(), Some(home_dir().join("a")));
        assert!(!nav.can_back());

        assert_eq!(nav.forward(), Some(home_dir().join("b")));
        assert_eq!(nav.current(), &home_dir().join("b"));
    }

    #[test]
    fn neue_navigation_wirft_vorwaertshistorie_weg() {
        let mut nav = NavHistory::new(home_dir().join("a"));
        nav.navigate(home_dir().join("b"));
        nav.back();
        nav.navigate(home_dir().join("z"));

        assert_eq!(nav.current(), &home_dir().join("z"));
        assert_eq!(nav.entries.len(), 2, "b sollte aus der Historie gefallen sein");
        assert!(!nav.can_forward());
    }

    #[test]
    fn up_geht_zum_elternverzeichnis_und_stoppt_beim_root() {
        let mut nav = NavHistory::new(home_dir().join("bilder") .join("urlaub"));
        let elter = nav.up().expect("elter sollte existieren");
        assert_eq!(elter, home_dir().join("bilder"));

        nav.navigate(elter);
        assert_eq!(nav.up(), Some(home_dir()));

        nav.navigate(home_dir());
        assert_eq!(nav.up(), Some(home_dir().parent().unwrap().to_path_buf()));
    }

    #[test]
    fn expand_path_loest_tilde_relative_und_unregelmaessige_pfade() {
        use std::path::Path;
        // Hermetisch: Temp-Verzeichnis als Basis, „~“ ist immer vorhanden
        let tmp = std::env::temp_dir().join(format!("aquarium-expand-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("unterordner")).unwrap();

        assert_eq!(expand_path("~", Path::new("/tmp")), Some(home_dir()));
        assert_eq!(
            expand_path("unterordner", &tmp),
            Some(tmp.join("unterordner"))
        );
        assert_eq!(
            expand_path("/etc", Path::new("/tmp")),
            Some(PathBuf::from("/etc"))
        );
        // „..“ wird aufgelöst, nicht vorhandene Ziele werden abgelehnt
        assert_eq!(expand_path("..", &tmp.join("unterordner")), Some(tmp.clone()));
        assert_eq!(expand_path("gibtsnicht", &tmp), None);
        assert_eq!(expand_path("", &tmp), None);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Funktions-Test: Baut die echte UI und „klickt“ die Buttons an
    /// (emit_clicked == echter Klick). Prüft Navigation, Pfadanzeige,
    /// Historie und Sidebar-Orte.
    #[gtk::test]
    fn buttons_navigieren_wirklich() {
        let app = gtk::Application::builder()
            .application_id("org.jonas.aquarium.funktionstest")
            .build();
        let win = build_ui(&app);
        let entry = find_widget_by_name(&win, "pathbar")
            .and_then(|w| w.downcast::<gtk::Entry>().ok())
            .expect("kein Pfad-Entry");
        let store = find_widget_by_name(&win, "fileview_tree")
            .and_then(|w| w.downcast::<gtk::TreeView>().ok())
            .and_then(|t| t.model())
            .and_downcast::<gtk::TreeModelFilter>()
            .expect("kein Filter-Modell");
        let button = |name: &str| {
            find_button(&win, name).unwrap_or_else(|| panic!("Button {name} fehlt"))
        };

        // 1. Beim Start ist Home geladen und die Pfadanzeige zeigt ihn
        assert!(
            store.iter_n_children(None) > 0,
            "Home-Verzeichnis sollte beim Start geladen sein"
        );
        let home = home_dir();
        assert_eq!(entry.text(), home.to_string_lossy().as_ref());

        // 2. „Hoch“ → Elternverzeichnis
        let parent = home.parent().unwrap().to_path_buf();
        button("btn-up").emit_clicked();
        assert_eq!(entry.text(), parent.to_string_lossy().as_ref());

        // 3. „Zurück“ → wieder Home
        button("btn-back").emit_clicked();
        assert_eq!(entry.text(), home.to_string_lossy().as_ref());

        // 4. „Vorwärts“ → wieder Elternverzeichnis
        button("btn-fwd").emit_clicked();
        assert_eq!(entry.text(), parent.to_string_lossy().as_ref());

        // 5. Pfad-Eingabe: „~“ + Enter → Home
        entry.set_text("~");
        entry.emit_activate();
        assert_eq!(entry.text(), home.to_string_lossy().as_ref());

        // 6. Pfad-Eingabe mit ungültigem Ziel: nichts passiert, Text bleibt
        //    stehen (damit der Nutzer ihn korrigieren kann)
        entry.set_text("gibtsnicht-xyz");
        entry.emit_activate();
        assert_eq!(entry.text(), "gibtsnicht-xyz", "ungültige Eingabe darf nicht weg");

        // 7. Home über die Gehe-zu-Aktion (Button entfiel im kompakten Layout)
        entry.set_text("../");
        entry.emit_activate();
        gtk::prelude::WidgetExt::activate_action(&win, "win.go-home", None).ok().unwrap();
        assert_eq!(entry.text(), home.to_string_lossy().as_ref());

        // 8. Sidebar-Ort → Ort-Pfad
        let places = find_widget_by_name(&win, "places-list")
            .and_then(|w| w.downcast::<gtk::ListBox>().ok())
            .expect("keine Orte-Liste");
        if let Some(row) = places.row_at_index(1) {
            row.emit_activate();
            let expected = place_path(sidebar::PLACES[1].0);
            assert_eq!(entry.text(), expected.to_string_lossy().as_ref());
        }

        // 9. Doppelklick auf einen Ordner navigiert hinein (hermetisch):
        //    Temp-Verzeichnis mit Unterordner ansteuern, dann Pfad aktivieren
        let tmp = std::env::temp_dir().join(format!("aquarium-klick-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("aaa-ordner")).unwrap();
        std::fs::write(tmp.join("b.txt"), "x").unwrap();

        entry.set_text(tmp.to_string_lossy().as_ref());
        entry.emit_activate();
        assert_eq!(entry.text(), tmp.to_string_lossy().as_ref());

        // Zeile 0 ist „aaa-ordner“ (Ordner zuerst) → Doppelklick hinein
        let tree = find_widget_by_name(&win, "fileview_tree")
            .and_then(|w| w.downcast::<gtk::TreeView>().ok())
            .expect("kein TreeView");
        tree.emit_row_activated(&gtk::TreePath::from_indices(&[0]), None);
        assert_eq!(
            entry.text(),
            tmp.join("aaa-ordner").to_string_lossy().as_ref(),
            "Doppelklick auf Ordner sollte hineinnavigieren"
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Funktions-Test der Menüleiste: Versteckte Dateien umschalten,
    /// Neuer Ordner anlegen, Gehe zu Startordner.
    #[gtk::test]
    fn menubar_aktiviert_funktionen() {
        let app = gtk::Application::builder()
            .application_id("org.jonas.aquarium.menutest")
            .build();
        let win = build_ui(&app);

        let menubar = find_widget_by_name(&win, "menubar")
            .and_then(|w| w.downcast::<gtk::PopoverMenuBar>().ok())
            .expect("Menüleiste fehlt");
        let _ = menubar;

        let entry = find_widget_by_name(&win, "pathbar")
            .and_then(|w| w.downcast::<gtk::Entry>().ok())
            .expect("kein Pfad-Entry");
        let store = find_widget_by_name(&win, "fileview_tree")
            .and_then(|w| w.downcast::<gtk::TreeView>().ok())
            .and_then(|t| t.model())
            .and_downcast::<gtk::TreeModelFilter>()
            .expect("kein Filter-Modell");

        // Temp-Verzeichnis: eine sichtbare, eine versteckte Datei
        let tmp = std::env::temp_dir().join(format!("aquarium-menu-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("sichtbar.txt"), "x").unwrap();
        std::fs::write(tmp.join(".versteckt.txt"), "x").unwrap();

        entry.set_text(tmp.to_string_lossy().as_ref());
        entry.emit_activate();
        assert_eq!(store.iter_n_children(None), 1, "versteckt sollte standardmäßig aus sein");

        // Ansicht → Versteckte Dateien einschalten
        assert!(
            gtk::prelude::WidgetExt::activate_action(&win, "win.toggle-hidden", None).is_ok(),
            "Aktion win.toggle-hidden sollte existieren"
        );
        assert_eq!(store.iter_n_children(None), 2);

        // Datei → Neuer Ordner
        gtk::prelude::WidgetExt::activate_action(&win, "win.new-folder", None).expect("Aktion fehlt");
        assert!(tmp.join("Neuer Ordner").is_dir(), "Ordner sollte angelegt sein");
        assert_eq!(store.iter_n_children(None), 3, "Liste sollte nach Neuer-Ordner neu laden");

        // Gehe zu → Startordner
        gtk::prelude::WidgetExt::activate_action(&win, "win.go-home", None).expect("Aktion fehlt");
        assert_eq!(entry.text(), home_dir().to_string_lossy().as_ref());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Statusleiste zeigt die Dolphin-artige Zählung; Kontextmenü-Aktionen existieren.
    #[gtk::test]
    fn statusbar_und_kontextaktionen() {
        let app = gtk::Application::builder()
            .application_id("org.jonas.aquarium.statustest")
            .build();
        let win = build_ui(&app);

        let status = find_widget_by_name(&win, "statusbar-label")
            .and_then(|w| w.downcast::<gtk::Label>().ok())
            .expect("kein Statusbar-Label");
        let text = status.text().to_string();
        assert!(
            text.contains("Ordner") && text.contains("Dateien"),
            "Status sollte „X Ordner, Y Dateien“ zeigen, war: {text}"
        );

        // Auswahl → Status wechselt auf Auswahlzählung (Zeilenauswahl simulieren)
        let tree = find_widget_by_name(&win, "fileview_tree")
            .and_then(|w| w.downcast::<gtk::TreeView>().ok())
            .expect("kein TreeView");
        let store = tree
            .model()
            .and_downcast::<gtk::TreeModelFilter>()
            .expect("kein Filter-Modell");
        let _ = store;
        if let Some(iter) = tree.model().and_then(|m| m.iter_first()) {
            tree.selection().select_iter(&iter);
            assert!(
                status.text().contains("ausgewählt"),
                "Nach Auswahl sollte „1 ausgewählt“ stehen, war: {}",
                status.text()
            );
        }

        // Kontextmenü-Aktionen sind erreichbar (ohne Auswahl = No-Op)
        tree.selection().unselect_all();
        for action in ["win.open-selected", "win.rename", "win.trash", "win.delete-permanent"] {
            assert!(
                gtk::prelude::WidgetExt::activate_action(&win, action, None).is_ok(),
                "Aktion {action} fehlt"
            );
        }
    }

    /// Manueller Screenshot-Helfer (nicht Teil der normalen Test-Suite):
    ///   GDK_BACKEND=x11 cargo test screenshot_mit_ausgewaehlter_datei -- --ignored
    /// Baut die echte UI auf einem schlichten Fenster, wählt eine Datei-Zeile
    /// aus und zeigt das Fenster ~8 Sekunden lang – genug Zeit, um z. B.
    /// mit `import -window <id>` von außen einen Screenshot zu machen.
    #[gtk::test]
    #[ignore]
    fn screenshot_mit_ausgewaehlter_datei() {
        use crate::ui::{fileview, pathbar, sidebar, titlebar};

        super::apply_liquid_glass_css();

        let window = gtk::Window::new();
        window.set_title(Some("aquarium"));
        window.set_default_size(1200, 800);
        window.set_decorated(false);

        // Gleicher Aufbau wie build_ui, nur ohne gtk::Application
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(0)
            .build();
        let title_bar = titlebar::build_titlebar();
        let splitter = gtk::Paned::builder()
            .orientation(gtk::Orientation::Horizontal)
            .wide_handle(true)
            .build();
        let sidebar = sidebar::build_sidebar();
        let main_col = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(0)
            .build();
        main_col.append(&pathbar::build_pathbar_full().root);
        main_col.append(&fileview::build_fileview_full().root);
        splitter.set_start_child(Some(&sidebar));
        splitter.set_end_child(Some(&main_col));
        splitter.set_position(240);
        root.append(&title_bar);
        root.append(&splitter);
        window.set_child(Some(&root));

        // TreeView über den Widget-Baum suchen und Zeile 4 ("Foto.png") wählen
        let splitter = root
            .last_child()
            .and_then(|c| c.downcast::<gtk::Paned>().ok())
            .expect("kein Splitter");
        let main_col = splitter.end_child().expect("keine Hauptspalte");
        let fileview = main_col.last_child().expect("kein Fileview");
        // TreeView ist selbst scrollable → kein Viewport dazwischen
        let scroll = fileview
            .first_child()
            .and_then(|c| c.downcast::<gtk::ScrolledWindow>().ok())
            .expect("kein Scroll");
        let tree = scroll
            .child()
            .and_then(|c| c.downcast::<gtk::TreeView>().ok())
            .expect("kein TreeView");
        tree.selection().select_path(&gtk::TreePath::from_indices(&[4]));

        window.present();

        // Main-Context ~8 Sekunden laufen lassen; ein Timeout pro Iteration
        // sorgt dafür, dass iteration(true) nicht endlos blockiert.
        let ctx = glib::MainContext::default();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
        while std::time::Instant::now() < deadline {
            glib::timeout_add_local_once(std::time::Duration::from_millis(100), || {});
            ctx.iteration(true);
        }
    }
}
