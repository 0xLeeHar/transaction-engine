use std::time::{SystemTime, UNIX_EPOCH};

pub type Timestamp = u128;

pub(crate) fn current_timestamp() -> Timestamp {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before 1970");

    since_epoch.as_millis()
}
