use adw::prelude::*;
use glib::object::Cast;
use glib::subclass::types::ObjectSubclassIsExt;
use gtk4::{
    ColumnView, ColumnViewColumn, Label, ListItem, ScrolledWindow, SignalListItemFactory,
    SingleSelection, TreeExpander, TreeListModel, TreeListRow, gio,
};
use std::cell::RefCell;

use crate::acpi::namespace::{NamespaceNode, NodeType};

// --- Object subclass: wraps NamespaceNode for GIO list models ---

mod imp {
    use std::cell::RefCell;

    use glib::subclass::prelude::*;

    use crate::acpi::namespace::NamespaceNode;

    #[derive(Default)]
    pub struct NsNode {
        pub data: RefCell<Option<NamespaceNode>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for NsNode {
        const NAME: &'static str = "AcpiNsNode";
        type Type = super::NsNodeObject;
        type ParentType = glib::Object;
    }

    impl ObjectImpl for NsNode {}
}

glib::wrapper! {
    pub struct NsNodeObject(ObjectSubclass<imp::NsNode>);
}

impl NsNodeObject {
    pub fn new(node: NamespaceNode) -> Self {
        let obj: Self = glib::Object::builder().build();
        obj.imp().data.replace(Some(node));
        obj
    }

    pub fn name(&self) -> String {
        self.imp()
            .data
            .borrow()
            .as_ref()
            .map(|n| n.name.clone())
            .unwrap_or_default()
    }

    pub fn node_type(&self) -> NodeType {
        self.imp()
            .data
            .borrow()
            .as_ref()
            .map(|n| n.node_type.clone())
            .unwrap_or(NodeType::Other)
    }

    pub fn children_count(&self) -> usize {
        self.imp()
            .data
            .borrow()
            .as_ref()
            .map(|n| n.children.len())
            .unwrap_or(0)
    }

    pub fn children(&self) -> Vec<NamespaceNode> {
        self.imp()
            .data
            .borrow()
            .as_ref()
            .map(|n| n.children.clone())
            .unwrap_or_default()
    }

    pub fn line_number(&self) -> usize {
        self.imp()
            .data
            .borrow()
            .as_ref()
            .map(|n| n.line_number)
            .unwrap_or(0)
    }

    pub fn full_path(&self) -> String {
        self.imp()
            .data
            .borrow()
            .as_ref()
            .map(|n| n.full_path.clone())
            .unwrap_or_default()
    }
}

// --- Helper: type prefix ---

fn type_prefix(nt: &NodeType) -> &'static str {
    match nt {
        NodeType::Device => "🖥",
        NodeType::Scope => "📁",
        NodeType::Method => "⚙",
        NodeType::Processor => "🧠",
        NodeType::PowerResource => "🔋",
        NodeType::ThermalZone => "🌡",
        NodeType::Name => "📄",
        NodeType::Other => "❓",
    }
}

// --- Tree widget ---

#[derive(Clone)]
pub struct NamespaceTree {
    pub column_view: ColumnView,
    pub scrolled_window: ScrolledWindow,
    pub search_entry: gtk4::SearchEntry,
    root_node: RefCell<Option<NamespaceNode>>,
}

impl NamespaceTree {
    pub fn new() -> Self {
        let factory = SignalListItemFactory::new();

        factory.connect_setup(|_factory, obj| {
            let list_item = obj.downcast_ref::<ListItem>().expect("Expected ListItem");
            let expander = TreeExpander::new();
            let label = Label::new(None);
            label.set_halign(gtk4::Align::Start);
            label.set_margin_start(4);
            expander.set_child(Some(&label));
            list_item.set_child(Some(&expander));
        });

        factory.connect_bind(|_factory, obj| {
            let list_item = obj.downcast_ref::<ListItem>().expect("Expected ListItem");
            let tree_list_row = list_item
                .item()
                .and_then(|item| item.downcast::<TreeListRow>().ok())
                .expect("Expected TreeListRow");

            let expander = list_item
                .child()
                .and_then(|c| c.downcast::<TreeExpander>().ok())
                .expect("Expected TreeExpander");

            expander.set_list_row(Some(&tree_list_row));

            let item = tree_list_row.item();
            if let Some(ns_obj) = item.and_then(|i| i.downcast::<NsNodeObject>().ok()) {
                if let Some(child) = expander.child()
                    && let Some(label) = child.downcast_ref::<Label>()
                {
                    let prefix = type_prefix(&ns_obj.node_type());
                    label.set_text(&format!("{} {}", prefix, ns_obj.name()));
                }

                expander.set_hide_expander(ns_obj.children_count() == 0);
            }
        });

        let column = ColumnViewColumn::new(Some("Namespace"), Some(factory));
        column.set_expand(true);
        let column_view = ColumnView::new(None::<SingleSelection>);
        column_view.append_column(&column);

        let scrolled_window = ScrolledWindow::new();
        scrolled_window.set_child(Some(&column_view));
        scrolled_window.set_vexpand(true);

        let search_entry = gtk4::SearchEntry::new();
        search_entry.set_placeholder_text(Some("Search names..."));

        NamespaceTree {
            column_view,
            scrolled_window,
            search_entry,
            root_node: RefCell::new(None),
        }
    }

    pub fn populate(&self, root: &NamespaceNode) -> Option<SingleSelection> {
        self.root_node.replace(Some(root.clone()));
        self.build_model(root)
    }

    pub fn apply_filter(&self, query: &str) {
        if let Some(ref root) = *self.root_node.borrow() {
            if query.is_empty() {
                self.build_model(root);
            } else {
                let filtered = filter_node(root, query);
                self.build_model(&filtered);
            }
        }
    }

    fn build_model(&self, root: &NamespaceNode) -> Option<SingleSelection> {
        let root_store = gio::ListStore::new::<NsNodeObject>();
        for child in &root.children {
            root_store.append(&NsNodeObject::new(child.clone()));
        }

        let root_model = root_store.upcast::<gio::ListModel>();

        let create_model_func = {
            move |item: &glib::Object| -> Option<gio::ListModel> {
                if let Some(ns_obj) = item.downcast_ref::<NsNodeObject>()
                    && ns_obj.children_count() > 0
                {
                    let store = gio::ListStore::new::<NsNodeObject>();
                    for child in ns_obj.children() {
                        store.append(&NsNodeObject::new(child));
                    }
                    return Some(store.upcast::<gio::ListModel>());
                }
                None
            }
        };

        let tree_list_model = TreeListModel::new(root_model, false, true, create_model_func);

        let sel = SingleSelection::new(Some(tree_list_model));
        self.column_view.set_model(Some(&sel));
        Some(sel)
    }
}

fn node_or_child_matches(node: &NamespaceNode, query: &str) -> bool {
    let lower = query.to_lowercase();
    node.name.to_lowercase().contains(&lower)
        || node
            .children
            .iter()
            .any(|c| node_or_child_matches(c, query))
}

fn filter_node(node: &NamespaceNode, query: &str) -> NamespaceNode {
    let lower = query.to_lowercase();
    let name_matches = node.name.to_lowercase().contains(&lower);

    let filtered_children: Vec<NamespaceNode> = node
        .children
        .iter()
        .filter(|c| node_or_child_matches(c, query))
        .map(|c| filter_node(c, query))
        .collect();

    let keep = name_matches || !filtered_children.is_empty();

    if keep {
        NamespaceNode {
            children: filtered_children,
            ..node.clone()
        }
    } else {
        // shouldn't be called since we already check node_or_child_matches
        node.clone()
    }
}
