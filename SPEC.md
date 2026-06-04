# acpi-scope — Project Spec

## Goal
A native GTK4/libadwaita desktop app for browsing, disassembling, and
diffing ACPI tables on Linux. Written in Rust.

## Non-negotiable rules
- All fallible functions return `Result<T, AcpiError>` (defined in src/error.rs)
- No `.unwrap()` in src/ — only in tests
- No blocking the GTK main thread — use glib::spawn_future_local for async work
- `cargo build`, `cargo test`, and `cargo clippy -- -D warnings` must all pass before any feature is considered done
- Every public function in src/acpi/ must have a unit test

## Architecture
- src/acpi/      — pure logic, no GTK types, no UI concerns
- src/ui/        — GTK4 widgets only, communicates with acpi/ via message types
- src/messages.rs — shared message/event types between the two layers
- src/error.rs   — AcpiError enum, all variants defined here

## Features, in priority order
1. Read all ACPI tables from /sys/firmware/acpi/tables/
2. Display them in a ColumnView (name, size, OEM ID from binary header)
3. Select a table → disassemble via `iasl -d` → show DSL in a text view
4. Raw hex view alongside the DSL
5. Diff two tables' DSL output with line-level coloring
6. Scan disassembled DSL for _OSI calls, list results with context lines
7. Export selected table as .dat or .dsl via file chooser dialog

## Done means
- Feature works on a real Surface Book 2 running linux-surface kernel
- No compiler warnings, no clippy warnings
- Tests pass
- Decisions and trade-offs recorded in DECISIONS.md

## Feature Status
| # | Feature | Status |
| --- | --- | --- |
| 1 | ACPI table discovery | DONE |
| 2 | Display in ColumnView | DONE |
| 3 | Binary header parser | DONE |
| 4 | iasl disassembly | TODO |
| 5 | Hex view | TODO |
| 6 | Table diff | TODO |
| 7 | _OSI scanner | TODO |
| 8 | Export | TODO |