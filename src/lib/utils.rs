use chrono::{DateTime, TimeZone};
use uuid::Uuid;

use super::Uuid252;

pub fn to_base36(uuid: &Uuid) -> String {
    let chars = Uuid252::from(uuid)
    .collect::<Vec<_>>();

    chars.iter()
    .rev()
    .collect::<String>()
}

pub fn uuid_epoch<Tz: TimeZone>(instant: DateTime<Tz>) -> Uuid {
    use uuid::{Timestamp, timestamp::context::NoContext};

    let ts = Timestamp::from_unix(
        NoContext,
        instant.timestamp() as _,
        instant.timestamp_subsec_nanos()
    );
    Uuid::new_v7(ts)
}
