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
    window.present();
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
