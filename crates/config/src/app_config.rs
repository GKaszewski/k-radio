use super::{AuthConfig, ChartConfig, ServerConfig, StorageConfig};

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub auth: AuthConfig,
    pub storage: StorageConfig,
    pub chart: ChartConfig,
}
