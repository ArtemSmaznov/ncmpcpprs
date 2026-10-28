//! This module defines the top of the player, displaying current track and playback information.

use mpd::{Song, State};

use crate::app::Tab;

/// Player header with song and playback info.
#[derive(Debug)]
pub(crate) struct PlayerHeader<'a> {
    tab: &'a Tab,
    state: State,
    current_song: Option<Song>,
    volume: i8,
    flags: String,
}

impl<'a> PlayerHeader<'a> {
    /// Constructs a new instance of [`PlayerHeader`].
    pub fn new(
        tab: &'a Tab,
        state: &State,
        current_song: Option<&Song>,
        volume: i8,
        flags: &str,
    ) -> Self {
        Self {
            tab,
            state: state.to_owned(),
            current_song: current_song.cloned(),
            volume,
            flags: flags.to_owned(),
        }
    }

    pub fn tab(&self) -> &Tab {
        self.tab
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn current_song(&self) -> Option<&Song> {
        self.current_song.as_ref()
    }

    pub fn volume(&self) -> i8 {
        self.volume
    }

    /// Returns playback flags to display in the UI, e.g. `[rzscxU]`
    pub fn flags(&self) -> &str {
        &self.flags
    }
}
