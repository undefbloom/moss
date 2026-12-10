use chrono::{DateTime, FixedOffset};

pub struct GameVersion {
    pub name: String,
    pub channel: String,
    pub release_time: DateTime<FixedOffset>,
}
