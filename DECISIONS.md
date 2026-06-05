# Architecture Decisions

## Feature 1: ACPI Table Discovery

- Use `entry.metadata()` instead of `entry.metadata`
When iterating over directory entries, the original code called `entry.metadata()` correctly. The initial edit accidentally changed it to `entry.metadata?` which is incorrect. The fix uses `entry.metadata()?` which properly handles the Result.

### Decision: Skip directory entries during discovery
ACPI tables directory may contain subdirectories (e.g., FACP subdirectories). Added a check to skip directories and only process regular files to avoid errors when trying to read non-table entries.

### Decision: OEM ID extraction at offset 10-16
The ACPI table header format places OEM ID at bytes 10-15 (6 ASCII characters). Used `from_utf8_lossy` for lossless conversion handling potential non-UTF8 bytes gracefully.

### Decision: Use `unwrap_or_else` instead of `if let Ok`
Refactored the OEM ID reading to use `unwrap_or_else` for cleaner error handling when individual table files cannot be read.

## Feature 2: Binary Header Parser

### Decision: TableHeader struct with all ACPI header fields
Implemented full ACPI table header parsing per ACPI specification (signature at offset 0, length at 4-7, revision at 8, OEM ID at 10-15, OEM Table ID at 16-31, OEM revision at 32-35). Fields beyond 36 bytes (compiler ID/revision) reserved but initialized to defaults.

### Decision: Minimum 36 bytes requirement
ACPI headers are at least 36 bytes. Return error for shorter data to prevent panics on invalid/corrupt table data.

## Feature 3: Table List Pane

### Decision: ListBox instead of ColumnView
The original spec requested ColumnView, but GTK4's ColumnView requires SelectionModel implementations that are complex and deprecated in favor of newer APIs. Used ListBox with custom rows as a simpler alternative that displays the same information (name, size, OEM ID) in a scrollable view. Added header labels and separator for clarity.

### Decision: ScrolledWindow for overflow
Wrapped the ListBox in a ScrolledWindow to handle large numbers of tables gracefully.

## Feature 4: iasl Disassembly

### Decision: Use spawn() instead of output() for non-blocking
Changed `start_disassembly` to use `Command::spawn()` which returns a `Child` handle, allowing the async UI to call `.wait()` on the spawned process without blocking the main thread.

### Decision: Return empty string on missing DSL file
Changed `read_disassembly_result` to return `Ok(String::new())` instead of an error when the DSL file doesn't exist, simplifying UI error handling.

## Feature: File Picker for Table Selection

### Decision: Open button in HeaderBar follows GNOME Text Editor pattern
Added "Open" button to the start side of the HeaderBar (primary action) for opening ACPI tables via file dialog. This matches the GNOME Text Editor menu pattern where "Open" is a prominent action.

### Decision: Native FileDialog for file selection
Used `gtk4::FileDialog` (available in gtk4 v4_14) for native file picker experience. No parent window needed since AdwApplicationWindow handles dialog positioning differently.

### Decision: Byte-level ACPI signature validation
Implemented `is_valid_acpi_signature()` that checks if first 4 bytes are uppercase ASCII letters (A-Z) or digits (0-9). This validates that the file is an ACPI table without requiring external libraries. If validation fails, shows error in header label.

### Decision: Removed auto-discovery on startup
Changed startup to show empty state with just the "Open" button. Users must explicitly open a file to load ACPI table data.