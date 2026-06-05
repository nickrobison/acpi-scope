use std::rc::Rc;

use adw::prelude::*;
use adw::{Application, ApplicationWindow, NavigationPage};
use glib::object::Cast;
use gtk4::{FileDialog, Orientation};

use crate::acpi::namespace::parse_namespace;
use crate::ui::breadcrumb::set_breadcrumb;
use crate::ui::callbacks::handle_file_selection;
use crate::ui::content::create_content_area;
use crate::ui::namespace_tree::NamespaceTree;

pub fn setup_async_ui(app: &Application) {
    adw::StyleManager::default()
        .set_color_scheme(adw::ColorScheme::PreferLight);

    let window = ApplicationWindow::builder()
        .application(app)
        .default_width(1000)
        .default_height(700)
        .title("acpi-scope")
        .build();

    let header_bar = crate::ui::header::create_header_bar(app);

    let namespace_tree = Rc::new(NamespaceTree::new());
    let content = create_content_area();

    // Breadcrumb bar
    let breadcrumb_box = gtk4::Box::new(Orientation::Horizontal, 0);
    set_breadcrumb(&breadcrumb_box, &[]);

    // Right panel: breadcrumb + DSL text (overlay wraps scrolled_window)
    let right_panel = gtk4::Box::new(Orientation::Vertical, 0);
    right_panel.append(&breadcrumb_box);
    right_panel.append(&content.header_label);
    right_panel.append(&content.overlay);

    // Sidebar panel: search entry + tree
    let sidebar_panel = gtk4::Box::new(Orientation::Vertical, 0);
    sidebar_panel.append(&namespace_tree.search_entry);
    sidebar_panel.append(&namespace_tree.scrolled_window);

    let sidebar_page = NavigationPage::new(&sidebar_panel, "Namespaces");
    let content_page = NavigationPage::new(&right_panel, "DSL Source");

    // Wire search entry filtering
    let tree_filter = Rc::clone(&namespace_tree);
    namespace_tree
        .search_entry
        .connect_search_changed(move |entry| {
            let query = entry.text().to_string();
            tree_filter.apply_filter(&query);
        });

    // Navigation split view
    let split_view = adw::NavigationSplitView::new();
    split_view.set_sidebar(Some(&sidebar_page));
    split_view.set_content(Some(&content_page));
    split_view.set_min_sidebar_width(220.0);
    split_view.set_max_sidebar_width(350.0);

    let vbox = gtk4::Box::new(Orientation::Vertical, 0);
    window.set_content(Some(&vbox));
    vbox.append(&header_bar.0);
    vbox.append(&split_view);

    // File dialog
    let file_dialog = FileDialog::builder()
        .title("Open ACPI Table")
        .accept_label("Open")
        .build();

    let text_buffer = content.text_buffer.clone();
    handle_file_selection(
        &header_bar.1,
        file_dialog,
        &window,
        content.header_label.clone(),
        text_buffer.clone(),
    );

    // After text changes, parse namespace and wire selection scrolling
    let content_clone = content.clone();
    let selection_connected = std::cell::Cell::new(false);
    let tree_populate = Rc::clone(&namespace_tree);
    let breadcrumb_box_clone = breadcrumb_box.clone();
    text_buffer.connect_changed(move |buf| {
        let text = buf.text(&buf.start_iter(), &buf.end_iter(), false);
        content_clone.set_loaded(!text.is_empty());
        if !text.is_empty()
            && let Ok(root) = parse_namespace(&text)
            && let Some(sel) = tree_populate.populate(&root)
            && !selection_connected.replace(true)
        {
            let content = content_clone.clone();
            let breadcrumb = breadcrumb_box_clone.clone();
            sel.connect_selection_changed(move |sel, _, _| {
                if let Some(selected) = sel.selected_item()
                    && let Some(row) =
                        selected.downcast_ref::<gtk4::TreeListRow>()
                    && let Some(item) = row.item()
                    && let Some(ns_obj) =
                        item.downcast_ref::<
                            crate::ui::namespace_tree::NsNodeObject,
                        >()
                {
                    content.scroll_to_line(ns_obj.line_number());
                    // Update breadcrumb with path segments
                    let segments: Vec<String> = ns_obj
                        .full_path()
                        .split('.')
                        .map(|s| s.to_string())
                        .collect();
                    if !segments.is_empty() {
                        set_breadcrumb(&breadcrumb, &segments);
                    }
                }
            });
        }
    });

    window.present();
}
