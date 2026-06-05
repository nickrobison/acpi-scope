pub mod namespace;

use crate::error::{AcpiError, Result};
use crate::messages::{OsiCall, TableInfo};
use std::path::Path;
use std::process::Child;

pub fn is_valid_acpi_signature(data: &[u8]) -> bool {
    if data.len() < 4 {
        return false;
    }
    let sig = &data[0..4];
    // Check all 4 bytes are printable ASCII (uppercase letters and digits)
    sig.iter()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TableHeader {
    pub signature: String,
    pub length: u32,
    pub revision: u8,
    pub oem_id: String,
    pub oem_table_id: String,
    pub oem_revision: u32,
    pub compiler_id: String,
    pub compiler_revision: u32,
}

#[allow(dead_code)]
pub fn parse_table_header(data: &[u8]) -> Result<TableHeader> {
    if data.len() < 36 {
        return Err(AcpiError::Parse {
            signature: String::new(),
            reason: format!("Data too short: {} bytes, need at least 36", data.len()),
        });
    }

    let signature = String::from_utf8_lossy(&data[0..4]).into_owned();
    let length = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    let revision = data[8];
    let oem_id = String::from_utf8_lossy(&data[10..16]).into_owned();
    let oem_table_id = String::from_utf8_lossy(&data[16..32]).into_owned();
    let oem_revision = u32::from_le_bytes([data[32], data[33], data[34], data[35]]);

    Ok(TableHeader {
        signature,
        length,
        revision,
        oem_id,
        oem_table_id,
        oem_revision,
        compiler_id: String::new(),
        compiler_revision: 0,
    })
}

#[allow(dead_code)]
pub fn read_table(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(AcpiError::Io)
}

#[allow(dead_code)]
pub fn start_disassembly(table_path: &Path) -> Result<Child> {
    let dsl_path = table_path.with_extension("dsl");
    if dsl_path.exists() {
        std::fs::remove_file(&dsl_path).map_err(|e| AcpiError::Disasm {
            table: table_path.display().to_string(),
            reason: format!("Failed to remove stale DSL file: {}", e),
        })?;
    }

    let child = std::process::Command::new("iasl")
        .arg("-d")
        .arg(table_path)
        .spawn()
        .map_err(|e| AcpiError::Disasm {
            table: table_path.display().to_string(),
            reason: format!("Failed to run iasl: {}", e),
        })?;

    Ok(child)
}

#[allow(dead_code)]
pub fn read_disassembly_result(table_path: &Path) -> Result<String> {
    let dsl_path = table_path.with_extension("dsl");
    match std::fs::read_to_string(&dsl_path) {
        Ok(s) => Ok(s),
        Err(_) => Ok(String::new()),
    }
}

#[allow(dead_code)]
pub fn to_hex_string(data: &[u8]) -> String {
    let mut result = String::with_capacity(data.len() * 3);
    for byte in data {
        result.push_str(&format!("{:02x} ", byte));
    }
    result
}

#[allow(dead_code)]
pub fn format_hex_view(data: &[u8], bytes_per_line: usize) -> String {
    let mut result = String::new();
    for chunk in data.chunks(bytes_per_line) {
        for byte in chunk {
            result.push_str(&format!("{:02x} ", byte));
        }
        result.push_str("  ");
        for byte in chunk {
            let c = if *byte >= 0x20 && *byte <= 0x7e {
                *byte as char
            } else {
                '.'
            };
            result.push(c);
        }
        result.push('\n');
    }
    result
}

#[allow(dead_code)]
pub fn diff_tables(left: &str, right: &str) -> String {
    let left_lines: Vec<&str> = left.lines().collect();
    let right_lines: Vec<&str> = right.lines().collect();

    let mut result = String::new();
    let max_lines = left_lines.len().max(right_lines.len());

    for i in 0..max_lines {
        match (left_lines.get(i), right_lines.get(i)) {
            (Some(l), Some(r)) if l == r => {
                result.push_str(&format!("  {}\n", l));
            }
            (Some(l), Some(r)) => {
                result.push_str(&format!("< {}\n", l));
                result.push_str(&format!("> {}\n", r));
            }
            (Some(l), None) => {
                result.push_str(&format!("< {}\n", l));
            }
            (None, Some(r)) => {
                result.push_str(&format!("> {}\n", r));
            }
            (None, None) => {}
        }
    }
    result
}

#[allow(dead_code)]
pub fn find_osi_calls(dsl: &str) -> Vec<OsiCall> {
    dsl.lines()
        .enumerate()
        .filter(|(_, line)| line.contains("_OSI"))
        .map(|(i, line)| {
            let start = i.saturating_sub(2);
            let end = (i + 3).min(dsl.lines().count());
            let context = dsl
                .lines()
                .skip(start)
                .take(end - start)
                .collect::<Vec<_>>()
                .join("\\n");
            OsiCall {
                method: line.trim().to_string(),
                context,
            }
        })
        .collect()
}

#[allow(dead_code)]
pub fn discover_tables() -> Result<Vec<TableInfo>> {
    let base = Path::new("/sys/firmware/acpi/tables");

    if !base.exists() {
        return Err(AcpiError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("ACPI tables directory not found: {}", base.display()),
        )));
    }

    let entries = std::fs::read_dir(base)?;

    let mut tables = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        // Skip directories (e.g., FACP subdirectory entries)
        let metadata = entry.metadata()?;
        if metadata.is_dir() {
            continue;
        }

        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(s) => s.to_string(),
            None => "unknown".to_string(),
        };

        let size = metadata.len() as u32;

        let oem_id = match std::fs::read(&path) {
            Ok(data) => parse_oem_id(&data),
            Err(_) => "????".to_string(),
        };

        tables.push(TableInfo {
            name,
            size,
            path,
            oem_id,
        });
    }

    Ok(tables)
}

#[allow(dead_code)]
pub fn parse_oem_id(data: &[u8]) -> String {
    if data.len() >= 16 {
        String::from_utf8_lossy(&data[10..16]).into_owned()
    } else {
        "????".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_oem_id_valid() {
        let data = b"ABCDEFGHIJKLMNOP";
        let result = parse_oem_id(data);
        assert_eq!(result, "KLMNOP");
    }

    #[test]
    fn test_parse_oem_id_short() {
        let data = b"SHORT";
        let result = parse_oem_id(data);
        assert_eq!(result, "????");
    }

    #[test]
    fn test_parse_oem_id_empty() {
        let data = b"";
        let result = parse_oem_id(data);
        assert_eq!(result, "????");
    }

    #[test]
    fn test_parse_oem_id_exact() {
        let data = [0u8; 16];
        let result = parse_oem_id(&data);
        assert_eq!(result, "\0\0\0\0\0\0");
    }

    #[test]
    fn test_parse_table_header_valid() {
        let mut data = [0u8; 36];
        data[0..4].copy_from_slice(b"APIC");
        data[4..8].copy_from_slice(&36u32.to_le_bytes());
        data[8] = 2;
        data[10..16].copy_from_slice(b"OEMID\0");
        data[16..32].fill(0);
        data[32..36].copy_from_slice(&0x01020304u32.to_le_bytes());

        let header = parse_table_header(&data).unwrap();
        assert_eq!(header.signature, "APIC");
        assert_eq!(header.length, 36);
        assert_eq!(header.revision, 2);
        assert_eq!(header.oem_id, "OEMID\0");
    }

    #[test]
    fn test_parse_table_header_minimum() {
        let mut data = [0u8; 36];
        data[0..4].copy_from_slice(b"TEST");
        data[4..8].copy_from_slice(&36u32.to_le_bytes());

        let header = parse_table_header(&data).unwrap();
        assert_eq!(header.signature, "TEST");
        assert_eq!(header.length, 36);
    }

    #[test]
    fn test_parse_table_header_too_short() {
        let data = b"TOOSHORT";
        let result = parse_table_header(data);
        assert!(result.is_err());
    }

    #[test]
    fn test_read_table_success() {
        let temp_dir = tempfile::tempdir().unwrap();
        let file_path = temp_dir.path().join("test_table.bin");
        let data = b"test data content";
        std::fs::write(&file_path, data).unwrap();

        let result = read_table(&file_path).unwrap();
        assert_eq!(result, data);
    }

    #[test]
    fn test_read_table_not_found() {
        let result = read_table(Path::new("/nonexistent/path/table.bin"));
        assert!(result.is_err());
    }

    #[test]
    fn test_read_disassembly_result_empty_when_missing() {
        let temp_path = Path::new("/nonexistent/does_not_exist");
        let result = read_disassembly_result(temp_path).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_find_osi_calls_detects_method() {
        let dsl = "Method (XYZ, 1) {\n    _OSI (\"Windows 2012\")\n}\n";
        let calls = find_osi_calls(dsl);
        assert_eq!(calls.len(), 1);
        assert!(calls[0].method.contains("_OSI"));
    }

    #[test]
    fn test_start_disassembly_missing_table() {
        let result = start_disassembly(Path::new("/nonexistent/table.bin"));
        assert!(result.is_err());
    }
}
