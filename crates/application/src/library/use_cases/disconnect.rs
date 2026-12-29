use std::sync::Arc;

use domain::errors::DomainError;
use domain::ports::{LibraryConnectionCommandPort, StationQueryPort};
use domain::user::UserId;

use crate::broadcast::Broadcaster;
use crate::station::StationDirectory;

pub struct Deps {
    pub connections: Arc<dyn LibraryConnectionCommandPort>,
    pub stations: Arc<dyn StationQueryPort>,
    pub directory: Arc<StationDirectory>,
    pub broadcaster: Arc<Broadcaster>,
}

#[tracing::instrument(skip_all, fields(user_id = %user_id))]
pub async fn execute(user_id: &UserId, deps: &Deps) -> Result<(), DomainError> {
    deps.directory.leave_library(user_id).await?;
    deps.connections.delete(user_id).await?;
    for station in deps.stations.owned_by(user_id).await? {
        deps.broadcaster.close(&station.id).await;
    }
    Ok(())
}
