use std::time::Duration;

use mpd::Status;

/// Player footer with progress bar.
#[derive(Debug, Default)]
pub(crate) struct PlayerFooter {
    pub(crate) status: Status,
    pub(crate) elapsed: Duration,
    pub(crate) duration: Duration,
}

impl PlayerFooter {
    /// Constructs a new instance of [`PlayerFooter`].
    pub fn new(status: &Status, elapsed: Duration, duration: Duration) -> Self {
        let status = status.to_owned();
        Self {
            status,
            elapsed,
            duration,
        }
    }
}
