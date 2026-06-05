use std::rc::Rc;

use adw::prelude::*;
use adw::{Application, ApplicationWindow, HeaderBar, NavigationPage, ToolbarView};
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

    // Main toolbar integrates header bar + split view
    let main_toolbar = ToolbarView::new();
    let (main_header, open_button) = crate::ui::header::create_header_bar(app);
    main_toolbar.add_top_bar(&main_header);

    let namespace_tree = Rc::new(NamespaceTree::new());
    let content = create_content_area();

    // --- Content panel (right side) ---
    let breadcrumb_box = gtk4::Box::new(Orientation::Horizontal, 0);
    set_breadcrumb(&breadcrumb_box, &[]);

    let content_toolbar = ToolbarView::new();
    let content_header = HeaderBar::new();
    content_header.set_show_title(false);
    content_header.set_decoration_layout(Some(":"));

    let content_title = gtk4::Box::new(Orientation::Vertical, 0);
    content_title.set_valign(gtk4::Align::Center);
    content_title.append(&breadcrumb_box);
    content_title.append(&content.header_label);

    content_header.set_title_widget(Some(&content_title));
    content_toolbar.add_top_bar(&content_header);
    content_toolbar.set_content(Some(&content.stack));

    // --- Sidebar panel (left side) ---
    let sidebar_panel = gtk4::Box::new(Orientation::Vertical, 0);
    sidebar_panel.append(&namespace_tree.search_entry);
    sidebar_panel.append(&namespace_tree.scrolled_window);

    let sidebar_page = NavigationPage::new(&sidebar_panel, "Namespaces");
    let content_page = NavigationPage::new(&content_toolbar, "DSL Source");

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

    main_toolbar.set_content(Some(&split_view));
    window.set_content(Some(&main_toolbar));

    // File dialog
    let file_dialog = FileDialog::builder()
        .title("Open ACPI Table")
        .accept_label("Open")
        .build();

    let text_buffer = content.text_buffer.clone();
    handle_file_selection(
        &open_button,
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
