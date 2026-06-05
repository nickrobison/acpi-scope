use std::path::PathBuf;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TableInfo {
    pub name: String,
    pub size: u32,
    pub path: PathBuf,
    pub oem_id: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum AppMessage {
    TablesLoaded(Vec<TableInfo>),
    DisasmCompleted(String),
    DisasmFailed(String),
    DiffCompleted(String),
    OsiCallsFound(Vec<OsiCall>),
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct OsiCall {
    pub method: String,
    pub context: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum UiEvent {
    TableSelected(PathBuf),
    DiffRequested { left: PathBuf, right: PathBuf },
    OsiScanRequested(String),
    ExportRequested(ExportFormat),
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum ExportFormat {
    Binary,
    Dsl,
}
