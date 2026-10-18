use std::time::Duration;

/// Player footer with progress bar.
#[derive(Debug, Default)]
pub(crate) struct PlayerFooter {
    pub(crate) elapsed: Duration,
    pub(crate) duration: Duration,
}

impl PlayerFooter {
    /// Constructs a new instance of [`PlayerFooter`].
    pub fn new(elapsed: Duration, duration: Duration) -> Self {
        Self { elapsed, duration }
    }
}
