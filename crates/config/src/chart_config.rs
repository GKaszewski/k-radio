const DEFAULT_SOURCE_URL: &str =
    "https://raw.githubusercontent.com/mhollingshead/billboard-hot-100/main/all.json";

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default)]
pub struct ChartConfig {
    pub enabled: bool,
    pub source_url: String,
}

impl Default for ChartConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            source_url: DEFAULT_SOURCE_URL.into(),
        }
    }
}
