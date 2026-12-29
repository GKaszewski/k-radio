use chrono::{DateTime, Utc};

use crate::user::UserId;

use super::{StationColour, StationId, StationName, StationRules};

#[derive(Debug, Clone)]
pub struct Station {
    pub id: StationId,
    pub owner: UserId,
    pub name: StationName,
    pub colour: StationColour,
    pub rules: StationRules,
    pub created_at: DateTime<Utc>,
}

impl Station {
    pub fn new(
        owner: UserId,
        name: StationName,
        colour: StationColour,
        rules: StationRules,
    ) -> Self {
        Self {
            id: StationId::generate(),
            owner,
            name,
            colour,
            rules,
            created_at: Utc::now(),
        }
    }
}
