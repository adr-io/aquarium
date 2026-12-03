use gtk4 as gtk;
use gtk::prelude::*;

mod ui;

use ui::styles::apply_liquid_glass_css;

fn build_ui(app: &gtk::Application) {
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

    let path_bar = ui::pathbar::build_pathbar();
    let tool_bar = ui::toolbar::build_toolbar();
    let file_view = ui::fileview::build_fileview();

    main_col.append(&path_bar);
    main_col.append(&tool_bar);
    main_col.append(&file_view);

    splitter.set_start_child(Some(&sidebar));
    splitter.set_end_child(Some(&main_col));
    splitter.set_position(240);

    root.append(&splitter);

    window.set_child(Some(&root));
    // Wir haben eine eigene Titelleiste – keine Breeze-Deko von KWin
    window.set_decorated(false);
    window.present();

    // Kurz nach dem Mapping: KWin-Frosted-Glass hinter dem Fenster aktivieren
    let win_for_blur = window.clone();
    glib::timeout_add_local_once(
        std::time::Duration::from_millis(120),
        move || {
            enable_kde_blur(&win_for_blur);
        },
    );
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
        build_ui(app);
    });

    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Manueller Screenshot-Helfer (nicht Teil der normalen Test-Suite):
    ///   GDK_BACKEND=x11 cargo test screenshot_mit_ausgewaehlter_datei -- --ignored
    /// Baut die echte UI auf einem schlichten Fenster, wählt eine Datei-Zeile
    /// aus und zeigt das Fenster ~8 Sekunden lang – genug Zeit, um z. B.
    /// mit `import -window <id>` von außen einen Screenshot zu machen.
    #[gtk::test]
    #[ignore]
    fn screenshot_mit_ausgewaehlter_datei() {
        use crate::ui::{fileview, pathbar, sidebar, titlebar, toolbar};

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
        main_col.append(&pathbar::build_pathbar());
        main_col.append(&toolbar::build_toolbar());
        main_col.append(&fileview::build_fileview());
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
