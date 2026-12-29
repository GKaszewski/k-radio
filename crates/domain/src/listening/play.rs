use chrono::{DateTime, Utc};

use crate::track::TrackId;
use crate::user::UserId;

crate::macros::uuid_id!(PlayId);

#[derive(Debug, Clone)]
pub struct Play {
    pub id: PlayId,
    pub user_id: UserId,
    pub track_id: TrackId,
    pub heard_at: DateTime<Utc>,
    pub attempts: u32,
}

impl Play {
    pub fn new(user_id: UserId, track_id: TrackId, heard_at: DateTime<Utc>) -> Self {
        Self {
            id: PlayId::generate(),
            user_id,
            track_id,
            heard_at,
            attempts: 0,
        }
    }
}
