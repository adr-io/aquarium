use gtk4 as gtk;
use gtk::{CssProvider, gdk};

/// Wende das Liquid Glass Theme an: fast durchsichtig, Wassertropfen-Linsen
/// (Apple Liquid Glass). Echtes Backdrop-Blurring liefert KWin über
/// _KDE_NET_WM_BLUR_BEHIND_REGION (siehe main.rs::enable_kde_blur).
pub fn apply_liquid_glass_css() {
    let css = r#"
/* ============================================================
   aquarium — Liquid Glass (Wassertropfen)
   - Fenster fast ganz durchsichtig (alpha ~0.05)
   - KWin blur macht den Hintergrund milchig
   - Elemente wie Tropfen: transparenter Kern, helle Ränder,
     specular Highlight oben, Refraktions-Kante unten
   ============================================================ */

/* Root-Fenster: dunkle Glasscheibe mit Linsenschimmer von oben.
   Etwas mehr Deckkraft als reines Weiß-Glas, damit Text lesbar bleibt. */
window {
    background: linear-gradient(
        to bottom,
        rgba(20, 28, 46, 0.46),
        rgba(6, 10, 20, 0.58)
    );
    border: 1px solid rgba(255, 255, 255, 0.38);
    border-radius: 30px;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.50);
}

/* Menüleiste: hauchdünne Glasscheibe oben */
menubar {
    background: rgba(255, 255, 255, 0.06);
    border-bottom: 1px solid rgba(255, 255, 255, 0.14);
    border-top-left-radius: 26px;
    border-top-right-radius: 26px;
    font-size: 11px;
}

menubar item {
    color: #eef6ff;
    padding: 3px 10px;
    border-radius: 10px;
    text-shadow: 0 1px 3px rgba(0, 0, 0, 0.55);
    transition: all 120ms ease-out;
}

menubar item:hover {
    background: rgba(255, 255, 255, 0.14);
}

/* Popover-Menüs: dunkles Glas */
popover.menu > contents {
    background: rgba(14, 20, 34, 0.92);
    border: 1px solid rgba(255, 255, 255, 0.28);
    border-radius: 14px;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.30);
}

popover.menu item {
    color: #eef6ff;
    padding: 6px 14px;
    border-radius: 8px;
}

popover.menu item:hover {
    background: rgba(120, 214, 255, 0.22);
}

/* Sidebar: klare Scheibe, nur Kante sichtbar */
sidebar, box#sidebar {
    background: rgba(255, 255, 255, 0.07);
    border: none;
    border-right: 1px solid rgba(255, 255, 255, 0.14);
    border-top-left-radius: 26px;
    border-bottom-left-radius: 26px;
    color: #eef6ff;
    font-size: 12px;
    padding: 8px 6px;
}

/* Adwaita macht List/ScrolledWindow opak – für Glas durchsichtig schalten.
   Höhere Spezifität, damit die Theme-Regeln (list.view o. ä.) verlieren. */
list, listview, listbox, scrolledwindow, viewport,
list.places-list, listview#fileview_list,
scrolledwindow.sidebar-scroll, scrolledwindow#fileview_scroll {
    background: transparent;
    border: none;
}

/* Achtung: Element-Selektoren matchen GTK-CSS-Node-Namen (box, row, …),
   nicht set_widget_name() – daher #ID/Klassen-Selektoren verwenden! */
box#sidebar row.place-row {
    background: rgba(255, 255, 255, 0.08);
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 9px;
    color: #eef6ff;
    padding: 4px 10px;
    margin: 2px 5px;
    min-height: 28px;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.14);
}

box#sidebar row.place-row:hover {
    background: rgba(255, 255, 255, 0.18);
    color: #ffffff;
    border: 1px solid rgba(255, 255, 255, 0.45);
}

box#sidebar row.place-row:selected {
    background: rgba(120, 214, 255, 0.28);
    color: #ffffff;
    border: 1px solid rgba(160, 228, 255, 0.70);
}

/* Sidebar-Header */
sidebar label#sidebar-header {
    color: rgba(238, 246, 255, 0.62);
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.6px;
    margin-top: 2px;
    margin-bottom: 6px;
}

/* Kopfbereich (Custom Title Bar): durchsichtig */
box#titlebar {
    background: transparent;
    border-radius: 24px;
    margin-top: 4px;
    padding: 2px 8px;
}

/* Fenster-Buttons: runde Tropfen */
box#titlebar button#winbtn {
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.26);
    border-radius: 9px;
    color: #eef6ff;
    min-width: 26px;
    min-height: 24px;
    font-weight: bold;
    font-size: 11px;
    transition: all 120ms ease-out;
}

box#titlebar button#winbtn:hover {
    background: rgba(255, 255, 255, 0.16);
    color: #ffffff;
    border-color: rgba(255, 255, 255, 0.50);
}

box#titlebar button#winclose:hover {
    background: rgba(255, 110, 190, 0.30);
    border-color: rgba(255, 130, 205, 0.65);
    color: #ffffff;
}

box#titlebar button#winmin:hover {
    background: rgba(140, 255, 205, 0.28);
    border-color: rgba(160, 255, 220, 0.62);
    color: #ffffff;
}

box#titlebar button#winmax:hover {
    background: rgba(120, 214, 255, 0.30);
    border-color: rgba(150, 228, 255, 0.64);
    color: #ffffff;
}

/* Pfadleiste: Tropfen-Pill, nur Rand + Highlight */
box#pathbar-row {
    margin: 4px 8px 4px 8px;
    spacing: 4px;
}

box#pathbar-row button.nav-btn {
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.20);
    border-radius: 8px;
    color: #eef6ff;
    min-width: 28px;
    min-height: 24px;
    padding: 2px;
}

box#pathbar-row button.nav-btn:hover {
    background: rgba(120, 214, 255, 0.24);
    border-color: rgba(150, 228, 255, 0.55);
    color: #ffffff;
}

/* Breadcrumbs (Dolphin/Explorer-Stil) */
box#pathbar-row box#pathbar-crumbs button.crumb {
    background: transparent;
    border: none;
    border-radius: 7px;
    color: rgba(238, 246, 255, 0.78);
    padding: 3px 8px;
    font-size: 11px;
    min-height: 22px;
}

box#pathbar-row box#pathbar-crumbs button.crumb:hover {
    background: rgba(255, 255, 255, 0.12);
    color: #ffffff;
}

label.crumb-current {
    color: #ffffff;
    font-size: 11px;
    font-weight: 700;
    padding: 3px 8px;
    min-height: 22px;
    text-shadow: 0 1px 3px rgba(0, 0, 0, 0.60);
}

label.crumb-sep {
    color: rgba(238, 246, 255, 0.45);
    font-size: 11px;
}

entry#pathbar {
    background: rgba(255, 255, 255, 0.10);
    border: 1px solid rgba(255, 255, 255, 0.30);
    border-radius: 9px;
    color: #f4faff;
    padding: 2px 10px;
    font-size: 11px;
    min-height: 24px;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.30);
}

entry#pathbar:focus {
    border: 1.5px solid rgba(150, 228, 255, 0.85);
    background: rgba(255, 255, 255, 0.10);
}

/* Nav-Buttons (Geschwister der Entry, daher über die Bar ansprechen) */
box#pathbar-row button.nav-btn {
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.20);
    border-radius: 16px;
    color: #eef6ff;
    min-width: 32px;
    min-height: 30px;
    padding: 4px;
}

box#pathbar-row button.nav-btn:hover {
    background: rgba(120, 214, 255, 0.24);
    border-color: rgba(150, 228, 255, 0.55);
    color: #ffffff;
}

/* Dateiansicht: komplett offen, nur Zeilen als Tropfen */
scrolledwindow#fileview_scroll {
    background: transparent;
    border: none;
    border-radius: 0;
}

box#fileview {
    background: transparent;
    border: none;
    border-radius: 20px;
    margin: 0 10px 10px 10px;
}

treeview#fileview_tree, listview#fileview_list {
    background: transparent;
    border: none;
    color: #f4faff;
    font-size: 11px;
    padding: 0;
    margin: 0;
}

treeview#fileview_tree row, listview#fileview_list row {
    background: transparent;
    border: none;
    border-radius: 9px;
    margin: 1px 4px;
    padding: 3px 9px;
    color: #f4faff;
}

treeview#fileview_tree row:hover, listview#fileview_list row:hover {
    background: rgba(255, 255, 255, 0.11);
    border: 1px solid rgba(255, 255, 255, 0.30);
    color: #ffffff;
}

/* TreeView-Zeilen sind keine Widgets – Selektion erscheint am treeview-Node */
treeview#fileview_tree:selected,
treeview#fileview_tree row:selected,
treeview#fileview_tree:selected:focus,
listview#fileview_list row:selected {
    background: rgba(120, 214, 255, 0.22);
    border: 1px solid rgba(150, 228, 255, 0.62);
    color: #ffffff;
}

/* Spaltenköpfe: unsichtbar, nur Schrift */
treeview#fileview_tree column header, listview#fileview_list column header {
    background: transparent;
    color: rgba(238, 246, 255, 0.65);
    border: none;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.4px;
    padding: 6px 9px;
}

/* Scrollbars: hauchzart */
scrollbar {
    background: transparent;
    border: none;
    border-radius: 6px;
}

scrollbar slider {
    background: rgba(255, 255, 255, 0.22);
    border: none;
    border-radius: 6px;
    min-width: 10px;
    min-height: 10px;
}

scrollbar slider:hover {
    background: rgba(255, 255, 255, 0.40);
}

/* Lesbarkeit: kräftigerer Text-Schatten überall */
label {
    text-shadow: 0 1px 3px rgba(0, 0, 0, 0.60);
}

/* Statusleiste: dezente Zählung unten */
box#statusbar {
    background: rgba(255, 255, 255, 0.05);
    border-top: 1px solid rgba(255, 255, 255, 0.12);
    padding: 3px 14px;
    font-size: 11px;
}

box#statusbar label {
    color: rgba(238, 246, 255, 0.75);
}

/* Allgemeine Buttons: Wassertropfen */
button {
    background: rgba(255, 255, 255, 0.10);
    border: 1px solid rgba(255, 255, 255, 0.26);
    border-radius: 16px;
    color: #f4faff;
    padding: 5px 14px;
    font-size: 12px;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.30);
    transition: all 120ms ease-out;
}

button:hover {
    background: rgba(120, 214, 255, 0.26);
    border: 1px solid rgba(150, 228, 255, 0.60);
    color: #ffffff;
}

button:active {
    background: rgba(255, 130, 205, 0.32);
    border: 1px solid rgba(255, 150, 220, 0.72);
    color: #ffffff;
}

/* Tooltip */
tooltip {
    background: rgba(10, 14, 22, 0.85);
    color: #f4faff;
    border: 1px solid rgba(255, 255, 255, 0.35);
    border-radius: 10px;
    padding: 6px 10px;
    font-size: 11px;
}

"#;
    let provider = CssProvider::new();
    let _ = provider.load_from_data(css);
    let display = gdk::Display::default().expect("Display");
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
