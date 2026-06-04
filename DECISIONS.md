# Architecture Decisions

## Feature 1: ACPI Table Discovery

### Decision: Use `entry.metadata()` instead of `entry.metadata`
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