//! This module defines the progress bar positioned at the bottom of the player.

use std::time::Duration;

use mpd::State;

/// Player footer with progress bar.
#[derive(Debug, Default)]
pub(crate) struct PlayerFooter {
    state: State,
    elapsed: Duration,
    duration: Duration,
    error: Option<String>,
}

impl PlayerFooter {
    /// Constructs a new instance of [`PlayerFooter`].
    pub fn new(
        state: &State,
        elapsed: &Duration,
        duration: &Duration,
        error: Option<&str>,
    ) -> Self {
        Self {
            state: state.to_owned(),
            elapsed: elapsed.to_owned(),
            duration: duration.to_owned(),
            error: error.map(|s| s.to_string()),
        }
    }

    /// Returns the playback [`State`].
    pub fn state(&self) -> &State {
        &self.state
    }

    /// Returns the elapsed [`Duration`] of the currently playing [`Song`].
    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// Returns the total [`Duration`] of the currently playing [`Song`].
    pub fn duration(&self) -> Duration {
        self.duration
    }

    /// Returns the playback error.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
}
