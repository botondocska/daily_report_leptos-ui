use daily_report_macros::{Importable};
use serde::{Deserialize, Serialize};

//#[derive(Debug, DbModel)]
//#[table = "file_path"]
pub struct FilePath {
    //#[pk]
    pub id: i64,
    pub path: String,
    pub file_name: String,
    pub file_type: String,
}

// What Tauri sends/receives over the wire
#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct FilePathDto {
    pub id: Option<i64>,
    pub path: String,
    pub file_name: String,
    pub file_type: Option<String>,
}

impl From<FilePath> for FilePathDto {
    fn from(p: FilePath) -> Self {
        Self {
            id: Some(p.id),
            path: p.path,
            file_name: p.file_name,
            file_type: Some(p.file_type),
        }
    }
}

impl TryFrom<FilePathDto> for FilePath {
    type Error = String;
    fn try_from(dto: FilePathDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            path: dto.path,
            file_name: dto.file_name,
            file_type: dto.file_type.unwrap_or_default(),
        })
    }
}
