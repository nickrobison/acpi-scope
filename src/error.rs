use std::fmt;

#[derive(Debug)]
#[allow(dead_code)]
pub enum AcpiError {
    Io(std::io::Error),
    Parse { signature: String, reason: String },
    Disasm { table: String, reason: String },
    Diff(String),
    Namespace(String),
}

impl fmt::Display for AcpiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AcpiError::Io(e) => write!(f, "IO error: {}", e),
            AcpiError::Parse { signature, reason } => {
                write!(f, "Parse error in {}: {}", signature, reason)
            }
            AcpiError::Disasm { table, reason } => {
                write!(f, "Disassembly error for {}: {}", table, reason)
            }
            AcpiError::Diff(msg) => write!(f, "Diff error: {}", msg),
            AcpiError::Namespace(msg) => write!(f, "Namespace error: {}", msg),
        }
    }
}

impl std::error::Error for AcpiError {}

impl From<std::io::Error> for AcpiError {
    fn from(e: std::io::Error) -> Self {
        AcpiError::Io(e)
    }
}

#[allow(dead_code)]
pub type Result<T> = std::result::Result<T, AcpiError>;
