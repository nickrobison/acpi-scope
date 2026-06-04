use crate::messages::TableInfo;
use crate::error::{AcpiError, Result};
use std::path::Path;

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
pub fn start_disassembly(table_path: std::path::PathBuf) -> Result<std::process::Child> {
    std::process::Command::new("iasl")
        .arg("-d")
        .arg(&table_path)
        .spawn()
        .map_err(|e| AcpiError::Disasm {
            table: table_path.display().to_string(),
            reason: format!("Failed to run iasl: {}", e),
        })
}

#[allow(dead_code)]
pub fn read_disassembly_result(table_path: &Path) -> Result<String> {
    let dsl_path = table_path.with_extension("dsl");
    match std::fs::read_to_string(&dsl_path) {
        Ok(s) => Ok(s),
        Err(_) => Ok(String::new()),
    }
}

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

        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "unknown".to_string());

        let size = metadata.len() as u32;

        let oem_id = std::fs::read(&path)
            .ok()
            .map(|data| parse_oem_id(&data))
            .unwrap_or_else(|| "????".to_string());

        tables.push(TableInfo {
            name,
            size,
            path,
            oem_id,
        });
    }

    Ok(tables)
}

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
}