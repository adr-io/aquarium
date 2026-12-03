use gtk4 as gtk;
use gtk::{CssProvider, gdk};

/// Wende das Liquid Glass Theme (LinkVegas Explorer-Style + Apple Liquid Glass) an.
pub fn apply_liquid_glass_css() {
    let css = r#"
/* ============================================================
   aquarium — Liquid Glass
   Inspiriert von:
     - LinkVegas Liquid Glass Explorer Style (Windows 11)
       * dunkle transluzente Oberfläche
       * runde Tabs / Adressleiste / Suchfeld
       * Glass-Buttons mit dünnen Rahmen
       * kompakte Kopfzeile, dunklere Sidebar
     - Apple Liquid Glass (iOS 26 / macOS Tahoe)
       * frosted glass, specular highlights, lensing, Schichten
   ============================================================ */

/* Root: dunkle, leicht transluzente Basis */
window {
    background-color: rgba(18, 22, 34, 0.82);
    border: 1px solid rgba(63, 208, 255, 0.35);
    border-radius: 22px;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.55);
}

/* Sidebar: dunkler, abgetrennt, läuft an den Kanten entlang */
sidebar, box#sidebar {
    background: linear-gradient(
        180deg,
        rgba(12, 16, 26, 0.92) 0%,
        rgba(8, 12, 20, 0.96) 100%
    );
    border: none;
    border-right: 1px solid rgba(63, 208, 255, 0.22);
    border-top-left-radius: 20px;
    border-bottom-left-radius: 20px;
    color: #cfe6f5;
    font-size: 12px;
    padding: 10px 6px;
    spacing: 4px;
}

sidebar button, sidebar row, sidebar listbox row {
    background: transparent;
    border: none;
    border-radius: 10px;
    color: #cfe6f5;
    padding: 8px 12px;
    margin: 2px 4px;
    text-align: left;
    min-height: 36px;
}

sidebar button:hover, sidebar row:hover, sidebar listbox row:hover {
    background: rgba(63, 208, 255, 0.18);
    color: #ffffff;
    border: 1px solid rgba(63, 208, 255, 0.45);
}

sidebar button:checked, sidebar row:selected, sidebar listbox row:selected {
    background: rgba(63, 208, 255, 0.32);
    color: #ffffff;
    border: 1px solid rgba(63, 208, 255, 0.70);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.10);
}

/* Pfadleiste: rund, glas */
entry#pathbar {
    background: rgba(20, 30, 52, 0.62);
    border: 1px solid rgba(63, 208, 255, 0.40);
    border-radius: 12px;
    color: #eaf8ff;
    padding: 6px 12px;
    font-size: 12px;
    margin: 8px 8px 4px 8px;
    min-height: 32px;
}

entry#pathbar:focus {
    border: 1.5px solid rgba(63, 208, 255, 0.85);
    background: rgba(26, 40, 68, 0.72);
}

/* Toolbar: kompakt, Glas, Navigation-Buttons rund */
box#toolbar {
    background: linear-gradient(
        180deg,
        rgba(22, 34, 58, 0.55) 0%,
        rgba(14, 22, 42, 0.68) 100%
    );
    border: 1px solid rgba(63, 208, 255, 0.30);
    border-radius: 12px;
    margin: 4px 8px 0 8px;
    padding: 6px 8px;
    spacing: 6px;
    min-height: 40px;
}

box#toolbar button {
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 10px;
    color: #cfe6f5;
    padding: 4px 12px;
    min-height: 30px;
    font-size: 11px;
    font-weight: 500;
}

box#toolbar button:hover {
    background: rgba(63, 208, 255, 0.28);
    border-color: rgba(63, 208, 255, 0.60);
    color: #ffffff;
}

box#toolbar button:active {
    background: rgba(208, 107, 255, 0.32);
    border-color: rgba(208, 107, 255, 0.75);
    color: #ffffff;
}

/* Dateiansicht: frosted, halbtransparenter Hintergrund */
scrolledwindow#fileview_scroll {
    background: rgba(8, 12, 22, 0.45);
    border: none;
    border-radius: 0;
}

box#fileview {
    background: rgba(10, 16, 28, 0.50);
    border: none;
    border-radius: 14px;
    margin: 0 8px 8px 8px;
    spacing: 0;
}

treeview#fileview_tree, listview#fileview_list {
    background: transparent;
    border: none;
    color: #eaf8ff;
    font-size: 12px;
    padding: 0;
    margin: 0;
}

treeview#fileview_tree row, listview#fileview_list row {
    background: transparent;
    border: none;
    border-radius: 8px;
    margin: 2px 4px;
    padding: 6px 10px;
    color: #eaf8ff;
}

treeview#fileview_tree row:hover, listview#fileview_list row:hover {
    background: rgba(125, 255, 192, 0.14);
    border: 1px solid rgba(125, 255, 192, 0.35);
    color: #ffffff;
}

treeview#fileview_tree row:selected, listview#fileview_list row:selected {
    background: rgba(63, 208, 255, 0.30);
    border: 1px solid rgba(63, 208, 255, 0.65);
    color: #ffffff;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.08);
}

/* Spaltenköpfe */
treeview#fileview_tree column header, listview#fileview_list column header {
    background: rgba(20, 34, 58, 0.50);
    color: #9db6cc;
    border: none;
    border-bottom: 1px solid rgba(63, 208, 255, 0.25);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.3px;
    padding: 6px 8px;
}

/* Scrollbars dezent */
scrollbar {
    background: transparent;
    border: none;
    border-radius: 6px;
    min-width: 10px;
    min-height: 10px;
}

scrollbar slider {
    background: rgba(63, 208, 255, 0.25);
    border: 1px solid rgba(63, 208, 255, 0.40);
    border-radius: 6px;
}

scrollbar slider:hover {
    background: rgba(63, 208, 255, 0.45);
}

/* Statuszeige dezent */
box#statusbar, label#statusbar {
    background: rgba(8, 12, 22, 0.40);
    color: #9db6cc;
    border-top: 1px solid rgba(63, 208, 255, 0.18);
    font-size: 11px;
    padding: 3px 10px;
    margin-top: 0;
}

/* Fensterschaltung (Custom Title Bar) */
box#titlebar {
    background: rgba(0, 0, 0, 0.00);
    border-bottom-left-radius: 20px;
    border-bottom-right-radius: 20px;
    margin-top: 8px;
    padding: 4px 12px;
    spacing: 8px;
}

box#titlebar button#winbtn {
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.10);
    border-radius: 10px;
    color: #9db6cc;
    min-width: 32px;
    min-height: 32px;
    font-weight: bold;
    font-size: 13px;
}

box#titlebar button#winbtn:hover {
    background: rgba(255, 255, 255, 0.14);
    color: #ffffff;
    border-color: rgba(255, 255, 255, 0.25);
}

box#titlebar button#winclose:hover {
    background: rgba(208, 107, 255, 0.30);
    border-color: rgba(208, 107, 255, 0.55);
    color: #ffffff;
}

box#titlebar button#winmin:hover {
    background: rgba(125, 255, 192, 0.30);
    border-color: rgba(125, 255, 192, 0.55);
    color: #ffffff;
}

box#titlebar button#winmax:hover {
    background: rgba(63, 208, 255, 0.30);
    border-color: rgba(63, 208, 255, 0.55);
    color: #ffffff;
}

/* Specular-Highlight-Kante oben (Liquid Glass Apple-Konzept) */
box#titlebar::border {
    border-top: 2px solid rgba(255, 255, 255, 0.25);
    border-top-left-radius: 20px;
    border-top-right-radius: 20px;
}

/* Allgemeine Buttons (glass) */
button {
    background: qlineargradient(
        x1:0, y1:0, x2:0, y2:1,
        stop:0 rgba(255, 255, 255, 0.12),
        stop:1 rgba(255, 255, 255, 0.04)
    );
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 10px;
    color: #eaf8ff;
    padding: 5px 14px;
    font-size: 12px;
}

button:hover {
    background: rgba(63, 208, 255, 0.30);
    border: 1px solid rgba(63, 208, 255, 0.65);
    color: #ffffff;
}

button:active {
    background: rgba(208, 107, 255, 0.35);
    border: 1px solid rgba(208, 107, 255, 0.80);
    color: #ffffff;
}

/* Tooltip */
tooltip {
    background: rgba(8, 12, 24, 0.94);
    color: #eaf8ff;
    border: 1px solid rgba(63, 208, 255, 0.55);
    border-radius: 8px;
    padding: 6px 10px;
    font-size: 11px;
}

"#;
    let provider = CssProvider::new();
    let _ = provider.load_from_data(css);
    let display = gtk::gdk::Display::default().expect("Display");
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}
