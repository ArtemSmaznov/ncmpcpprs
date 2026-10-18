use std::time::Duration;

use mpd::Status;

/// Player footer with progress bar.
#[derive(Debug, Default)]
pub(crate) struct PlayerFooter {
    status: Status,
    elapsed: Duration,
    duration: Duration,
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

    pub fn status(&self) -> &Status {
        &self.status
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    pub fn duration(&self) -> Duration {
        self.duration
    }
}
