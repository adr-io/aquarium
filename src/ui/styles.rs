use gtk4 as gtk;
use gtk::{CssProvider, gdk};

/// Wende das Liquid Glass Theme (LinkVegas Explorer-Style + Apple Liquid Glass) an.
pub fn apply_liquid_glass_css() {
    let css = r#"
/* ============================================================
   aquarium — Liquid Glass
   Zieloptik: LinkVegas Liquid Glass Explorer Style (Windows 11)
   + Apple Liquid Glass (iOS 26 / macOS Tahoe)
   - Dunkle, tief transluzente Basis
   - Runde Tabs, Adressleiste, Suchfeld
   - Glass-Buttons mit dünnen Cyan/Magenta/Grün-Rahmen
   - Kompakte Kopfzeile, dunklere Sidebar am Rand
   - Specular Highlights & Frosted Glass
   ============================================================ */

/* Root-Fenster: dunkles, transluzentes Glas mit starkem Rand */
window {
    background-color: rgba(14, 18, 30, 0.86);
    border: 1px solid rgba(63, 208, 255, 0.40);
    border-radius: 26px;
    box-shadow: 0 32px 96px rgba(0, 0, 0, 0.64);
}

/* Sidebar: dunkler, läuft an den Kanten entlang, abgetrennt */
sidebar, box#sidebar {
    background: linear-gradient(
        180deg,
        rgba(10, 14, 24, 0.94) 0%,
        rgba(6, 10, 18, 0.98) 100%
    );
    border: none;
    border-right: 1px solid rgba(63, 208, 255, 0.30);
    border-top-left-radius: 24px;
    border-bottom-left-radius: 24px;
    color: #cfe6f5;
    font-size: 12px;
    padding: 12px 8px;
    spacing: 6px;
}

sidebar button, sidebar row, sidebar listbox row {
    background: transparent;
    border: none;
    border-radius: 11px;
    color: #cfe6f5;
    padding: 9px 14px;
    margin: 3px 6px;
    text-align: left;
    min-height: 38px;
}

sidebar button:hover, sidebar row:hover, sidebar listbox row:hover {
    background: rgba(63, 208, 255, 0.16);
    color: #ffffff;
    border: 1px solid rgba(63, 208, 255, 0.45);
}

sidebar button:checked, sidebar row:selected, sidebar listbox row:selected {
    background: rgba(63, 208, 255, 0.30);
    color: #ffffff;
    border: 1px solid rgba(63, 208, 255, 0.72);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.12);
}

/* Sidebar-Header */
sidebar label#sidebar-header {
    color: #9db6cc;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.6px;
    margin-top: 4px;
    margin-bottom: 8px;
}

/* Kopfbereich (Custom Title Bar): kompakt, Glas */
box#titlebar {
    background: rgba(0, 0, 0, 0.00);
    border-bottom-left-radius: 24px;
    border-bottom-right-radius: 24px;
    margin-top: 8px;
    padding: 6px 14px;
    spacing: 10px;
}

box#titlebar button#winbtn {
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.09);
    border-radius: 10px;
    color: #9db6cc;
    min-width: 34px;
    min-height: 34px;
    font-weight: bold;
    font-size: 13px;
}

box#titlebar button#winbtn:hover {
    background: rgba(255, 255, 255, 0.12);
    color: #ffffff;
    border-color: rgba(255, 255, 255, 0.22);
}

box#titlebar button#winclose:hover {
    background: rgba(208, 107, 255, 0.28);
    border-color: rgba(208, 107, 255, 0.52);
    color: #ffffff;
}

box#titlebar button#winmin:hover {
    background: rgba(125, 255, 192, 0.28);
    border-color: rgba(125, 255, 192, 0.52);
    color: #ffffff;
}

box#titlebar button#winmax:hover {
    background: rgba(63, 208, 255, 0.28);
    border-color: rgba(63, 208, 255, 0.52);
    color: #ffffff;
}

/* Specular-Highlight-Kante oben (Apple Liquid Glass) */
box#titlebar::border {
    border-top: 2px solid rgba(255, 255, 255, 0.22);
    border-top-left-radius: 24px;
    border-top-right-radius: 24px;
}

/* Pfadleiste: rund, glasig, kompakt */
entry#pathbar {
    background: rgba(16, 24, 44, 0.60);
    border: 1px solid rgba(63, 208, 255, 0.42);
    border-radius: 13px;
    color: #eaf8ff;
    padding: 5px 12px;
    font-size: 12px;
    margin: 8px 10px 4px 10px;
    min-height: 32px;
}

entry#pathbar:focus {
    border: 1.5px solid rgba(63, 208, 255, 0.88);
    background: rgba(22, 36, 64, 0.70);
}

/* Navigations-Buttons in der Pfadleiste */
entry#pathbar button.nav-btn {
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.10);
    border-radius: 10px;
    color: #cfe6f5;
    min-width: 34px;
    min-height: 32px;
    padding: 4px;
}

entry#pathbar button.nav-btn:hover {
    background: rgba(63, 208, 255, 0.26);
    border-color: rgba(63, 208, 255, 0.55);
    color: #ffffff;
}

/* Toolbar: kompakt, Glas, Navigation-Buttons rund */
box#toolbar {
    background: linear-gradient(
        180deg,
        rgba(20, 32, 56, 0.52) 0%,
        rgba(12, 20, 40, 0.66) 100%
    );
    border: 1px solid rgba(63, 208, 255, 0.30);
    border-radius: 13px;
    margin: 4px 10px 0 10px;
    padding: 5px 10px;
    spacing: 8px;
    min-height: 40px;
}

box#toolbar button {
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.11);
    border-radius: 10px;
    color: #cfe6f5;
    padding: 4px 12px;
    min-height: 30px;
    font-size: 11px;
    font-weight: 500;
}

box#toolbar button:hover {
    background: rgba(63, 208, 255, 0.26);
    border-color: rgba(63, 208, 255, 0.58);
    color: #ffffff;
}

box#toolbar button:active {
    background: rgba(208, 107, 255, 0.30);
    border-color: rgba(208, 107, 255, 0.72);
    color: #ffffff;
}

/* Dateiansicht: frosted, halbtransparenter Hintergrund */
scrolledwindow#fileview_scroll {
    background: rgba(6, 10, 18, 0.42);
    border: none;
    border-radius: 0;
}

box#fileview {
    background: rgba(10, 16, 28, 0.48);
    border: none;
    border-radius: 16px;
    margin: 0 10px 10px 10px;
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
    border-radius: 9px;
    margin: 2px 5px;
    padding: 7px 11px;
    color: #eaf8ff;
}

treeview#fileview_tree row:hover, listview#fileview_list row:hover {
    background: rgba(125, 255, 192, 0.12);
    border: 1px solid rgba(125, 255, 192, 0.32);
    color: #ffffff;
}

treeview#fileview_tree row:selected, listview#fileview_list row:selected {
    background: rgba(63, 208, 255, 0.26);
    border: 1px solid rgba(63, 208, 255, 0.62);
    color: #ffffff;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.08);
}

/* Spaltenköpfe: dezent, dunkel */
treeview#fileview_tree column header, listview#fileview_list column header {
    background: rgba(18, 30, 54, 0.50);
    color: #9db6cc;
    border: none;
    border-bottom: 1px solid rgba(63, 208, 255, 0.22);
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.4px;
    padding: 6px 9px;
}

/* Scrollbars: sehr dezent */
scrollbar {
    background: transparent;
    border: none;
    border-radius: 6px;
    min-width: 10px;
    min-height: 10px;
}

scrollbar slider {
    background: rgba(63, 208, 255, 0.22);
    border: 1px solid rgba(63, 208, 255, 0.38);
    border-radius: 6px;
}

scrollbar slider:hover {
    background: rgba(63, 208, 255, 0.40);
}

/* Statuszeige dezent */
box#statusbar, label#statusbar {
    background: rgba(6, 10, 18, 0.38);
    color: #9db6cc;
    border-top: 1px solid rgba(63, 208, 255, 0.16);
    font-size: 11px;
    padding: 3px 10px;
    margin-top: 0;
}

/* Allgemeine Buttons (glass) */
button {
    background: qlineargradient(
        x1:0, y1:0, x2:0, y2:1,
        stop:0 rgba(255, 255, 255, 0.10),
        stop:1 rgba(255, 255, 255, 0.03)
    );
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 10px;
    color: #eaf8ff;
    padding: 5px 14px;
    font-size: 12px;
}

button:hover {
    background: rgba(63, 208, 255, 0.28);
    border: 1px solid rgba(63, 208, 255, 0.60);
    color: #ffffff;
}

button:active {
    background: rgba(208, 107, 255, 0.33);
    border: 1px solid rgba(208, 107, 255, 0.75);
    color: #ffffff;
}

/* Tooltip */
tooltip {
    background: rgba(6, 10, 18, 0.94);
    color: #eaf8ff;
    border: 1px solid rgba(63, 208, 255, 0.52);
    border-radius: 8px;
    padding: 6px 10px;
    font-size: 11px;
}

/* Tabs-ähnliche runden Elemente */
tab, box.tab {
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(63, 208, 255, 0.25);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[gtk::test]
    fn liquid_glass_css_laesst_sich_anwenden() {

        // Soll ohne Panik durchlaufen (Display muss vorhanden sein)
        apply_liquid_glass_css();
    }
}
