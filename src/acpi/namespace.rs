use crate::error::{AcpiError, Result};

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum NodeType {
    Device,
    Scope,
    Method,
    Processor,
    PowerResource,
    ThermalZone,
    Name,
    Other,
}

impl NodeType {
    #[allow(dead_code)]
    pub fn icon_name(&self) -> &'static str {
        match self {
            NodeType::Device => "computer-symbolic",
            NodeType::Scope => "folder-symbolic",
            NodeType::Method => "system-run-symbolic",
            NodeType::Processor => "cpu-symbolic",
            NodeType::PowerResource => "battery-symbolic",
            NodeType::ThermalZone => "weather-clear-symbolic",
            NodeType::Name => "text-x-generic-symbolic",
            NodeType::Other => "dialog-question-symbolic",
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct NamespaceNode {
    pub name: String,
    pub node_type: NodeType,
    pub line_number: usize,
    pub full_path: String,
    pub children: Vec<NamespaceNode>,
}

impl NamespaceNode {
    #[allow(dead_code)]
    pub fn root() -> Self {
        NamespaceNode {
            name: String::new(),
            node_type: NodeType::Scope,
            line_number: 0,
            full_path: String::new(),
            children: Vec::new(),
        }
    }
}

// Strip block-comment segments from a line so we don't parse declarations
// that appear inside /* ... */
#[allow(dead_code)]
fn strip_block_comment(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_block = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_block {
            if c == '*' && chars.peek() == Some(&'/') {
                chars.next();
                in_block = false;
            }
            continue;
        }
        if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            in_block = true;
            continue;
        }
        // Single-line comment — discard rest of line
        if c == '/' && chars.peek() == Some(&'/') {
            break;
        }
        out.push(c);
    }
    out
}

#[allow(dead_code)]
fn parse_declaration(line: &str) -> Option<(NodeType, String)> {
    let cleaned = strip_block_comment(line);
    let stripped = cleaned.trim();

    let patterns: &[(NodeType, &[&str])] = &[
        (NodeType::Device, &["Device"]),
        (NodeType::Scope, &["Scope"]),
        (NodeType::Method, &["Method"]),
        (NodeType::Processor, &["Processor"]),
        (NodeType::PowerResource, &["PowerResource"]),
        (NodeType::ThermalZone, &["ThermalZone"]),
        (NodeType::Name, &["Name"]),
    ];

    for (node_type, keywords) in patterns {
        for kw in *keywords {
            if let Some(rest) = stripped.strip_prefix(kw) {
                let after_kw = rest.trim_start();
                if let Some(inner) = after_kw.strip_prefix('(')
                    && let Some(paren_end) = inner.find(')')
                {
                    let args = &inner[..paren_end];
                    let name = args
                        .split(',')
                        .next()
                        .map(|s| s.trim().trim_matches('\\'))
                        .unwrap_or("Unknown")
                        .to_string();
                    if !name.is_empty() {
                        return Some((node_type.clone(), name));
                    }
                }
            }
        }
    }

    None
}

#[allow(dead_code)]
fn count_braces(line: &str) -> (usize, usize) {
    let mut in_string = false;
    let mut open = 0usize;
    let mut close = 0usize;
    for c in line.chars() {
        if c == '"' {
            in_string = !in_string;
        } else if !in_string {
            match c {
                '{' => open += 1,
                '}' => close += 1,
                _ => {}
            }
        }
    }
    (open, close)
}

/// Parse ACPI namespace hierarchy from DSL source text.
///
/// The parser scans lines, tracks brace depth, and identifies namespace
/// declarations (`Device`, `Scope`, `Method`, etc.) to build a tree.
#[allow(dead_code)]
pub fn parse_namespace(dsl: &str) -> Result<NamespaceNode> {
    // Arena-based construction: flat vec of nodes referenced by index.
    #[allow(dead_code)]
    struct FlatNode {
        name: String,
        node_type: NodeType,
        line_number: usize,
        full_path: String,
        children: Vec<usize>,
        parent: usize,
    }

    let mut arena: Vec<FlatNode> = Vec::new();
    // Root node at index 0
    arena.push(FlatNode {
        name: String::new(),
        node_type: NodeType::Scope,
        line_number: 0,
        full_path: String::new(),
        children: Vec::new(),
        parent: 0,
    });

    // Stack of parent indices; starts with root
    let mut parent_stack: Vec<usize> = vec![0];
    // Index of a node awaiting its opening brace
    let mut pending_parent: Option<usize> = None;

    for (i, raw_line) in dsl.lines().enumerate() {
        let cleaned = strip_block_comment(raw_line);
        let line = cleaned.trim();
        let line_number = i + 1;

        // Skip blank lines and single-line comments (already stripped by strip_block_comment)
        if line.is_empty() {
            continue;
        }

        let (open_count, close_count) = count_braces(line);

        // Check for declaration BEFORE processing braces on this line.
        // This handles "Device (PEGP) {" (decl + open brace on same line).
        let declared = parse_declaration(line);

        if let Some((ref node_type, ref decl_name)) = declared {
            let parent_idx = *parent_stack.last().unwrap();
            let parent_path = &arena[parent_idx].full_path;

            let full_path = if parent_path.is_empty() {
                decl_name.clone()
            } else {
                format!("{}.{}", parent_path, decl_name)
            };

            let node_idx = arena.len();
            arena.push(FlatNode {
                name: decl_name.clone(),
                node_type: node_type.clone(),
                line_number,
                full_path,
                children: Vec::new(),
                parent: parent_idx,
            });

            arena[parent_idx].children.push(node_idx);

            // If this line opens a block, the new node becomes the current parent
            if open_count > 0 {
                parent_stack.push(node_idx);
            } else {
                // Opening brace is on a following line
                pending_parent = Some(node_idx);
            }
        }

        // Process closing braces — pop parent stack
        for _ in 0..close_count {
            if parent_stack.len() > 1 {
                parent_stack.pop();
            }
        }

        // Process opening braces NOT associated with a declaration on this line
        // (i.e., bare `{` on its own line, closing a pending_parent)
        if open_count > 0
            && declared.is_none()
            && let Some(pending) = pending_parent.take()
        {
            parent_stack.push(pending);
        }
    }

    // Convert arena tree to recursive tree
    fn build_tree(arena: &[FlatNode], idx: usize) -> NamespaceNode {
        let node = &arena[idx];
        let children = node
            .children
            .iter()
            .map(|&child_idx| build_tree(arena, child_idx))
            .collect();
        NamespaceNode {
            name: node.name.clone(),
            node_type: node.node_type.clone(),
            line_number: node.line_number,
            full_path: node.full_path.clone(),
            children,
        }
    }

    if arena.len() <= 1 {
        return Err(AcpiError::Namespace(
            "No namespace declarations found in DSL".to_string(),
        ));
    }

    Ok(build_tree(&arena, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_device() {
        let dsl = r#"
DefinitionBlock ("", "DSDT", 2, "OEM", "TBL", 0x00000000)
{
    Device (PEGP)
    {
        Name (_HID, "ABCD1234")
    }
}"#;
        let tree = parse_namespace(dsl).unwrap();
        assert_eq!(tree.children.len(), 1);
        assert_eq!(tree.children[0].name, "PEGP");
        assert_eq!(tree.children[0].node_type, NodeType::Device);
    }

    #[test]
    fn test_parse_scope_and_devices() {
        let dsl = r#"
Scope (_SB)
{
    Device (PCI0) {
        Method (_PS0)
        {
            Store (0, Local0)
        }
    }
}
"#;
        let tree = parse_namespace(dsl).unwrap();
        assert_eq!(tree.children.len(), 1);
        let sb = &tree.children[0];
        assert_eq!(sb.name, "_SB");
        assert_eq!(sb.node_type, NodeType::Scope);
        assert_eq!(sb.children.len(), 1);
        assert_eq!(sb.children[0].name, "PCI0");
        assert_eq!(sb.children[0].node_type, NodeType::Device);
        assert_eq!(sb.children[0].children.len(), 1);
        assert_eq!(sb.children[0].children[0].name, "_PS0");
        assert_eq!(sb.children[0].children[0].node_type, NodeType::Method);
    }

    #[test]
    fn test_parse_multiple_devices() {
        let dsl = r#"
Scope (_SB)
{
    Device (BAT0) {}
    Device (BAT1) {}
    Device (EC0) {}
}
"#;
        let tree = parse_namespace(dsl).unwrap();
        let sb = &tree.children[0];
        assert_eq!(sb.name, "_SB");
        assert_eq!(sb.children.len(), 3);
        assert_eq!(sb.children[0].name, "BAT0");
        assert_eq!(sb.children[1].name, "BAT1");
        assert_eq!(sb.children[2].name, "EC0");
    }

    #[test]
    fn test_parse_line_numbers() {
        let dsl = "Scope (_SB)\n{\n    Device (PCI0) {}\n}\n";
        let tree = parse_namespace(dsl).unwrap();
        assert_eq!(tree.children[0].line_number, 1);
        assert_eq!(tree.children[0].children[0].line_number, 3);
    }

    #[test]
    fn test_parse_full_paths() {
        let dsl = r#"
Scope (_SB) {
    Device (PCI0) {
        Device (PEGP) {}
    }
}
"#;
        let tree = parse_namespace(dsl).unwrap();
        let pegp = &tree.children[0].children[0].children[0];
        assert_eq!(pegp.full_path, "_SB.PCI0.PEGP");
    }

    #[test]
    fn test_parse_empty_dsl_returns_error() {
        let result = parse_namespace("");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_names_only_dsl() {
        let dsl = r#"
Name (_HID, "PNP0C01")
Name (_UID, 0x00)
"#;
        let tree = parse_namespace(dsl).unwrap();
        assert_eq!(tree.children.len(), 2);
        assert_eq!(tree.children[0].name, "_HID");
        assert_eq!(tree.children[0].node_type, NodeType::Name);
    }

    #[test]
    fn test_parse_declaration_ignores_comments() {
        let dsl = r#"
Scope (_SB)
{
    // Device (REMOVED) { }
    Device (ACTUAL) { }
}
"#;
        let tree = parse_namespace(dsl).unwrap();
        let sb = &tree.children[0];
        assert_eq!(sb.children.len(), 1);
        assert_eq!(sb.children[0].name, "ACTUAL");
    }

    #[test]
    fn test_parse_line_number_accuracy() {
        let dsl = "\n\nScope (_SB)\n{\n    Device (PCI0) {}\n}\n";
        let tree = parse_namespace(dsl).unwrap();
        // Scope is on line 3 (0-indexed line 2, so 1-indexed is 3)
        assert_eq!(tree.children[0].line_number, 3);
        assert_eq!(tree.children[0].children[0].line_number, 5);
    }

    #[test]
    fn test_node_type_icon_name() {
        assert_eq!(NodeType::Device.icon_name(), "computer-symbolic");
        assert_eq!(NodeType::Scope.icon_name(), "folder-symbolic");
        assert_eq!(NodeType::Method.icon_name(), "system-run-symbolic");
        assert_eq!(NodeType::Processor.icon_name(), "cpu-symbolic");
        assert_eq!(NodeType::PowerResource.icon_name(), "battery-symbolic");
        assert_eq!(NodeType::ThermalZone.icon_name(), "weather-clear-symbolic");
        assert_eq!(NodeType::Name.icon_name(), "text-x-generic-symbolic");
        assert_eq!(NodeType::Other.icon_name(), "dialog-question-symbolic");
    }

    #[test]
    fn test_root_node_properties() {
        let root = NamespaceNode::root();
        assert_eq!(root.name, "");
        assert_eq!(root.node_type, NodeType::Scope);
        assert_eq!(root.line_number, 0);
        assert!(root.children.is_empty());
    }

    #[test]
    fn test_strip_block_comment_removes_block() {
        let result = strip_block_comment("Device /* hidden */ (PEGP)");
        assert_eq!(result, "Device  (PEGP)");
    }

    #[test]
    fn test_strip_block_comment_removes_line_comment() {
        let result = strip_block_comment("Device (PEGP) // comment");
        assert_eq!(result, "Device (PEGP) ");
    }
}
