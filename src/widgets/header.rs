use mpd::{Song, Status};

use crate::app::Tab;

/// Player header with song and playback info.
#[derive(Debug)]
pub(crate) struct PlayerHeader<'a> {
    tab: &'a Tab,
    status: Status,
    current_song: Option<Song>,
}

impl<'a> PlayerHeader<'a> {
    /// Constructs a new instance of [`PlayerHeader`].
    pub fn new(tab: &'a Tab, status: &Status, current_song: Option<&Song>) -> Self {
        Self {
            tab,
            status: status.to_owned(),
            current_song: current_song.cloned(),
        }
    }

    pub fn tab(&self) -> &Tab {
        self.tab
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    pub fn current_song(&self) -> Option<&Song> {
        self.current_song.as_ref()
    }

    /// Returns playback flags to display in the UI, e.g. `[rzscxU]`
    pub fn flags(&self) -> String {
        let off = '-';
        format!(
            "{}{}{}{}{}{}",
            if self.status.repeat { 'r' } else { off },
            if self.status.random { 'z' } else { off },
            if self.status.single { 's' } else { off },
            if self.status.consume { 'c' } else { off },
            if self.status.crossfade.is_some() {
                'x'
            } else {
                off
            },
            if self.status.updating_db.is_some() {
                'U'
            } else {
                off
            },
        )
    }
}
