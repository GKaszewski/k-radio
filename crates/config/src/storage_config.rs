const DEFAULT_DATA_DIR: &str = "./data";

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default)]
pub struct StorageConfig {
    pub data_dir: String,
    pub database_url: Option<String>,
    pub credential_encryption_key: Option<String>,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            data_dir: DEFAULT_DATA_DIR.into(),
            database_url: None,
            credential_encryption_key: None,
        }
    }
}
