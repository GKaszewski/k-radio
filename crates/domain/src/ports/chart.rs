use crate::chart::ChartEntry;
use crate::errors::DomainError;

#[async_trait::async_trait]
pub trait ChartPort: Send + Sync {
    async fn entries(&self) -> Result<Vec<ChartEntry>, DomainError>;
}
